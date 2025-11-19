// C:\Projects\current\Vishera\src\hooks\tauri\useHomeConnection.ts

import { useCallback, useEffect, useRef, useMemo } from "react"
import {
  connect,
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
    if (!selectedServer.uri?.startsWith("vless://")) {
      dispatch(setValidationError("Invalid server URI format"))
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
    async (uri: string, mode: ConnectionMode, maxRetries = 3) => {
      for (let attempt = 1; attempt <= maxRetries; attempt++) {
        try {
          console.log(`🔄 Connection attempt ${attempt}/${maxRetries}`)
          // Ждем чуть-чуть перед каждым подключением, чтобы система "отдышалась"
          if (attempt > 1) await new Promise(r => setTimeout(r, 2000))

          const result = await connect(uri, mode)
          console.log("✅ Connection success:", result)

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

  // --- CORE LOGIC: FORCE RECONNECT ---
  const performForceReconnect = useCallback(
    async (reason: string) => {
      // 1. Проверка блокировок
      if (operationLockRef.current) {
        console.warn(`🚫 Reconnect (${reason}) ignored: Locked`)
        return
      }

      // 2. Валидация
      if (!selectedServer || !validateConnectionParams()) {
        console.warn(`🚫 Reconnect (${reason}) aborted: Validation failed`)
        return
      }

      try {
        operationLockRef.current = true
        console.log(`🚀 Starting Force Reconnect. Reason: ${reason}`)
        dispatch(setIsReconnecting(true))

        // 3. Отключение (если подключены)
        if (status?.connected) {
          console.log("🔌 Disconnecting...")
          try {
            await disconnect()
          } catch (e) {
            console.warn("⚠️ Disconnect warning:", e)
          }

          // ВАЖНО: Большая пауза для освобождения DNS и портов
          console.log("⏳ Waiting for network release (3s)...")
          await new Promise(r => setTimeout(r, 3000))
        }

        // 4. Генерация конфига
        if (actualMode === "custom") {
          console.log("⚙️ Generating custom rules...")
          await generateCustomRuleConfig()
          console.log("⏳ Waiting for filesystem (1s)...")
          await new Promise(r => setTimeout(r, 1000))
        }

        // 5. Подключение
        console.log("🔗 Connecting...")
        await connectWithRetry(selectedServer.uri, actualMode)

        // 6. Финал
        await refetchStatus()
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err)
        console.error("❌ Reconnect failed:", msg)
        dispatch(setConnectionError(msg))
        dispatch(setConnectionStatus({ connected: false, running: true } as VisheraStatus))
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
    // Флаг монтирования нужен, чтобы отсечь первый рендер
    // НО: если мы вернулись со страницы настроек с флагом needsReconnect, мы ДОЛЖНЫ сработать
    const isMount = !isMountedRef.current

    // Проверка изменений
    const serverChanged = selectedServerId !== prevServerIdRef.current
    const regimeChanged = currentRegime !== prevRegimeRef.current
    const rulesChanged = customRuleState.needsReconnect

    // Обновляем рефы сразу
    if (isMount) {
      isMountedRef.current = true
      prevServerIdRef.current = selectedServerId
      prevRegimeRef.current = currentRegime
    }

    // Глобальные условия: не заняты, не в процессе
    if (isConnecting || isReconnecting || operationLockRef.current) {
      return
    }

    // --- ЛОГИКА ПРИНЯТИЯ РЕШЕНИЙ ---

    // Сценарий 1: Обновление правил (Высший приоритет)
    // Сработает даже при монтировании (возврат на Home)
    if (rulesChanged) {
      // Если мы подключены ИЛИ только что вернулись на страницу
      if (status?.connected) {
        dispatch(clearReconnectFlag()) // Сбрасываем флаг СРАЗУ
        performForceReconnect("Custom Rules Update")
        return
      } else {
        // Если не подключены, просто сбрасываем флаг
        dispatch(clearReconnectFlag())
        // И обновляем рефы изменений, чтобы не сработал Scenario 2
        prevServerIdRef.current = selectedServerId
        prevRegimeRef.current = currentRegime
        return
      }
    }

    // Сценарий 2: Смена настроек на лету (Только если подключены и не первый рендер)
    if (!isMount && status?.connected) {
      if (serverChanged || regimeChanged) {
        performForceReconnect("Settings Changed")
      }
    }

    // Обновляем рефы на случай, если реконнект не был вызван
    prevServerIdRef.current = selectedServerId
    prevRegimeRef.current = currentRegime
  }, [
    // Зависимости
    selectedServerId,
    currentRegime,
    customRuleState.needsReconnect,
    status?.connected,
    isConnecting,
    isReconnecting,
    dispatch,
    performForceReconnect,
  ])

  // --- MANUAL TOGGLE (Кнопка) ---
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

    // ПОДКЛЮЧЕНИЕ
    if (!validateConnectionParams() || !selectedServer) return

    try {
      operationLockRef.current = true
      dispatch(setIsConnecting(true))
      dispatch(clearErrors())

      if (actualMode === "custom") {
        await generateCustomRuleConfig()
        await new Promise(r => setTimeout(r, 500))
      }

      await connectWithRetry(selectedServer.uri, actualMode)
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
