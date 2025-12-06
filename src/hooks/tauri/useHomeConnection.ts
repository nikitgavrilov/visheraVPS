// src/hooks/tauri/useHomeConnection.ts

import { useCallback, useEffect, useRef, useMemo } from "react"
import {
  connectToLocation, // Используем новую команду
  disconnect,
  ConnectionMode,
  VisheraStatus,
} from "../../config/tauri.commands.config"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import {
  setConnectionStatus,
  setIsConnecting,
  setIsReconnecting,
  setConnectionError,
  setValidationError,
  clearErrors,
} from "../../store/slices/connection.slice"
import { clearReconnectFlag } from "../../store/slices/customRule.slice"
import { useCustomRule } from "./useCustomRule"
import { useAppStatus } from "./useAppStatus"
import { useAuth } from "./useAuth"

export const useHomeConnection = () => {
  const dispatch = useAppDispatch()

  // --- SELECTIONS ---
  const {
    currentRegime,
    status,
    isConnecting,
    isReconnecting,
    error: connectionError,
    validationError,
  } = useAppSelector(state => state.connection)

  const { list: servers, selectedServerId } = useAppSelector(state => state.servers)
  const customRuleState = useAppSelector(state => state.customRule)

  const selectedServer = useMemo(
    () => servers.find(s => s.id.toString() === selectedServerId) || null,
    [servers, selectedServerId]
  )

  const { isAuthenticated } = useAuth()
  const { refetch: refetchStatus } = useAppStatus()
  const { generateCustomRuleConfig, isCustomModeActive, generating } = useCustomRule()

  // --- REFS ---
  const prevServerIdRef = useRef<string | null>(selectedServerId)
  const prevRegimeRef = useRef<ConnectionMode | string>(currentRegime)
  const isMountedRef = useRef(false)

  // Глобальная блокировка операции внутри хука
  const operationLockRef = useRef(false)

  const actualMode = useMemo((): ConnectionMode => {
    if (currentRegime === "custom ru" && isCustomModeActive()) {
      return "custom"
    }
    return currentRegime as ConnectionMode
  }, [currentRegime, isCustomModeActive])

  // --- VALIDATION ---
  const validateConnectionParams = useCallback((): boolean => {
    if (!selectedServer) {
      dispatch(setValidationError("No server selected"))
      return false
    }
    // Для connectToLocation нам нужен ID, URI проверяется на бекенде
    if (!selectedServer.id) {
      dispatch(setValidationError("Invalid server ID"))
      return false
    }
    if (actualMode === "custom" && !isCustomModeActive()) {
      dispatch(setValidationError("Custom rule configuration is not active"))
      return false
    }
    dispatch(setValidationError(null))
    return true
  }, [selectedServer, actualMode, isCustomModeActive, dispatch])

  // --- CONNECT HELPER ---
  const connectWithRetry = useCallback(
    async (locationId: string, mode: ConnectionMode, maxRetries = 2) => {
      for (let attempt = 1; attempt <= maxRetries; attempt++) {
        try {
          console.log(`🔄 Connection/Switch attempt ${attempt}/${maxRetries} to ${locationId}`)
          if (attempt > 1) await new Promise(r => setTimeout(r, 1000))

          // ИСПОЛЬЗУЕМ connectToLocation ВМЕСТО connect
          // Это позволяет бекенду решить: делать Hot-Swap через API или полный рестарт
          const result = await connectToLocation(locationId, mode)
          console.log("✅ Connection/Switch success:", result)

          dispatch(setConnectionStatus(result))
          dispatch(clearErrors())
          return result
        } catch (error) {
          const msg = error instanceof Error ? error.message : String(error)
          console.warn(`⚠️ Attempt ${attempt} failed:`, msg)

          if (attempt === maxRetries) throw msg
        }
      }
    },
    [dispatch]
  )

  // --- CORE LOGIC: FORCE RECONNECT / SWITCH ---
  const performForceReconnect = useCallback(
    async (reason: string, forceFullRestart: boolean = false) => {
      // 1. Проверка блокировок
      if (operationLockRef.current) {
        console.warn(`🚫 Action (${reason}) ignored: Locked`)
        return
      }

      // 2. Валидация
      if (!selectedServer || !validateConnectionParams()) {
        console.warn(`🚫 Action (${reason}) aborted: Validation failed`)
        return
      }

      try {
        operationLockRef.current = true
        console.log(`🚀 Starting Action. Reason: ${reason}. ForceRestart: ${forceFullRestart}`)
        dispatch(setIsReconnecting(true))

        // 3. ЕСЛИ НУЖЕН ПОЛНЫЙ РЕСТАРТ (Смена режима или обновление правил)
        // Мы явно отключаемся.
        if (forceFullRestart && status?.connected) {
          console.log("🔌 Disconnecting for full restart...")
          try {
            await disconnect()
          } catch (e) {
            console.warn("⚠️ Disconnect warning:", e)
          }
          // Пауза для освобождения драйвера
          await new Promise(r => setTimeout(r, 700))
        }

        // 4. Генерация правил (если Custom)
        if (actualMode === "custom" && forceFullRestart) {
          console.log("⚙️ Generating custom rules...")
          await generateCustomRuleConfig()
          await new Promise(r => setTimeout(r, 300))
        }

        // 5. Подключение / Переключение
        // Если мы НЕ отключались (forceFullRestart = false), бекенд попытается сделать Hot-Swap через API
        console.log(`🔗 Connecting/Switching to ${selectedServer.id}...`)
        
        // Передаем ID сервера (ключ мапы), а не URI
        await connectWithRetry(selectedServer.id.toString(), actualMode)

        // 6. Финал
        await refetchStatus()
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err)
        console.error("❌ Action failed:", msg)
        dispatch(setConnectionError(msg))
        // Если не удалось переключиться, обновляем статус, возможно мы упали
        await refetchStatus() 
      } finally {
        operationLockRef.current = false
        dispatch(setIsReconnecting(false))
      }
    },
    [
      selectedServer,
      actualMode,
      validateConnectionParams,
      dispatch,
      status?.connected,
      generateCustomRuleConfig,
      connectWithRetry,
      refetchStatus,
    ]
  )

  // --- UNIFIED EFFECT: WATCH EVERYTHING ---
  useEffect(() => {
    const isMount = !isMountedRef.current

    const serverChanged = selectedServerId !== prevServerIdRef.current
    const regimeChanged = currentRegime !== prevRegimeRef.current
    const rulesChanged = customRuleState.needsReconnect

    if (isMount) {
      isMountedRef.current = true
      prevServerIdRef.current = selectedServerId
      prevRegimeRef.current = currentRegime
    }

    if (isConnecting || isReconnecting || operationLockRef.current) {
      return
    }

    // Сценарий 1: Обновление правил или смена режима (НУЖЕН РЕСТАРТ)
    if (rulesChanged || (status?.connected && regimeChanged)) {
        console.log("🔄 Configuration changed, requiring restart.")
        dispatch(clearReconnectFlag()) 
        // True = Force Full Restart
        performForceReconnect("Config/Regime Change", true)
        
        prevServerIdRef.current = selectedServerId
        prevRegimeRef.current = currentRegime
        return
    }

    // Сценарий 2: Смена сервера (HOT SWAP)
    if (!isMount && status?.connected && serverChanged && !regimeChanged) {
        console.log("⚡ Server changed, attempting hot-swap...")
        // False = Try API Hot-Swap first
        performForceReconnect("Server Switch", false)
    }

    prevServerIdRef.current = selectedServerId
    prevRegimeRef.current = currentRegime
  }, [
    selectedServerId,
    currentRegime,
    customRuleState.needsReconnect,
    status?.connected,
    isConnecting,
    isReconnecting,
    dispatch,
    performForceReconnect,
  ])

  // --- MANUAL TOGGLE (Кнопка Power) ---
  const handlePowerToggle = useCallback(async () => {
    if (operationLockRef.current || isConnecting || isReconnecting) return

    // ОТКЛЮЧЕНИЕ
    if (status?.connected) {
      try {
        operationLockRef.current = true
        dispatch(setIsConnecting(true))
        await disconnect()
        await refetchStatus()
        dispatch(setConnectionStatus({ connected: false, running: true } as VisheraStatus))
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err)
        dispatch(setConnectionError(msg))
      } finally {
        operationLockRef.current = false
        dispatch(setIsConnecting(false))
      }
      return
    }

    // ПОДКЛЮЧЕНИЕ (Первичный старт)
    if (!validateConnectionParams() || !selectedServer) return

    try {
      operationLockRef.current = true
      dispatch(setIsConnecting(true))
      dispatch(clearErrors())

      if (actualMode === "custom") {
        await generateCustomRuleConfig()
        await new Promise(r => setTimeout(r, 500))
      }

      // Используем connectToLocation и ID сервера
      await connectWithRetry(selectedServer.id.toString(), actualMode)
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      dispatch(setConnectionError(msg))
    } finally {
      operationLockRef.current = false
      dispatch(setIsConnecting(false))
    }
  }, [
    status?.connected,
    isConnecting,
    isReconnecting,
    validateConnectionParams,
    selectedServer,
    actualMode,
    generateCustomRuleConfig,
    connectWithRetry,
    dispatch,
    refetchStatus,
  ])

  const isDisabled =
    !selectedServer || !isAuthenticated || isConnecting || isReconnecting || generating

  return {
    selectedServer,
    currentRegime,
    validationError,
    connectionError,
    isConnecting: isConnecting || generating,
    isReconnecting,
    isDisabled,
    handlePowerToggle,
    status,
  }
}