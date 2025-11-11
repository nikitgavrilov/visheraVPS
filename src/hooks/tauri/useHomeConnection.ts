// useHomeConnection.ts
import { useState, useCallback, useMemo, useEffect, useRef } from "react"
import { IServer } from "../../types/IServer"
import { Regime } from "../../types/IRegime"
import { useConnection } from "../../hooks/tauri/useConnection"
import { useAppStatus } from "../../hooks/tauri/useAppStatus"
import { useCustomRule } from "../../hooks/tauri/useCustomRule"
import { useServers } from "../useServers"
import { useAuth } from "../../hooks/tauri/useAuth"

export const useHomeConnection = (currentRegime: Regime) => {
  const [selectedServer, setSelectedServer] = useState<IServer | null>(null)
  const [validationError, setValidationError] = useState<string | null>(null)
  const [isReconnecting, setIsReconnecting] = useState(false)
  const [isPowerButtonDisabled, setIsPowerButtonDisabled] = useState(false)

  const { connect, disconnect, connecting, disconnecting, connectionError } = useConnection()
  const { status, loading: statusLoading, refetch: refetchStatus } = useAppStatus()
  const {
    generateCustomRuleConfig,
    isCustomModeActive,
    generating: generatingCustomRule,
  } = useCustomRule()
  const { servers, loading: serversLoading } = useServers()
  const { isAuthenticated } = useAuth()

  // Refs для отслеживания предыдущих значений и предотвращения циклических вызовов
  const prevServerRef = useRef<IServer | null>(null)
  const prevRegimeRef = useRef<Regime>(currentRegime)
  const isMountedRef = useRef(false)
  const reconnectInProgressRef = useRef(false)

  // Вычисляем actualMode с помощью useMemo
  const actualMode = useMemo((): "rule" | "global" | "custom" => {
    if (currentRegime === "rule" && isCustomModeActive()) {
      return "custom"
    }
    return currentRegime as "rule" | "global" | "custom"
  }, [currentRegime, isCustomModeActive])

  // Функция валидации параметров подключения
  const validateConnectionParams = useCallback((): boolean => {
    if (!selectedServer) {
      setValidationError("No server selected")
      return false
    }

    if (!selectedServer.uri) {
      setValidationError("Selected server has no URI")
      return false
    }

    if (!selectedServer.uri.startsWith("vless://")) {
      setValidationError("Invalid server URI format. Must start with 'vless://'")
      return false
    }

    if (!currentRegime) {
      setValidationError("No regime selected")
      return false
    }

    if (actualMode === "custom" && !isCustomModeActive()) {
      setValidationError("Custom rule configuration is not active")
      return false
    }

    setValidationError(null)
    return true
  }, [selectedServer, currentRegime, actualMode, isCustomModeActive])

  // Функция для блокировки кнопки на время операции
  const withButtonLock = useCallback(
    async <T>(operation: () => Promise<T>): Promise<T> => {
      if (isPowerButtonDisabled) {
        console.log("🔒 [useHomeConnection] Button is already locked, ignoring request")
        throw new Error("Operation already in progress")
      }

      try {
        setIsPowerButtonDisabled(true)
        console.log("🔒 [useHomeConnection] Locking power button")
        return await operation()
      } finally {
        setIsPowerButtonDisabled(false)
        console.log("🔓 [useHomeConnection] Unlocking power button")
      }
    },
    [isPowerButtonDisabled]
  )

  // Функция для принудительного переподключения с отключением и подключением
  const performForceReconnect = useCallback(
    async (server: IServer, mode: "rule" | "global" | "custom") => {
      console.log("🔄 [useHomeConnection] Performing force reconnect...", {
        server: server?.title,
        mode,
      })

      try {
        // Сначала отключаем текущее соединение
        console.log("🔌 [useHomeConnection] Disconnecting current connection...")
        await disconnect()

        // Ждем немного чтобы убедиться что отключение завершено
        await new Promise(resolve => setTimeout(resolve, 1000))
        await refetchStatus()

        // Для custom режима генерируем конфигурацию
        if (mode === "custom") {
          console.log("🔄 [useHomeConnection] Generating custom rule configuration...")
          await generateCustomRuleConfig()
        }

        // Подключаемся к новому серверу
        console.log("🔗 [useHomeConnection] Connecting to new server...")
        await connect(server.uri, mode)
        await refetchStatus()

        console.log("✅ [useHomeConnection] Force reconnect completed successfully")
      } catch (error) {
        console.error("❌ [useHomeConnection] Force reconnect failed:", error)
        await refetchStatus()
        throw error
      }
    },
    [disconnect, connect, generateCustomRuleConfig, refetchStatus]
  )

  // Основная функция для выполнения подключения (для обычного подключения)
  const performConnection = useCallback(
    async (server: IServer, mode: "rule" | "global" | "custom") => {
      console.log("🔄 [useHomeConnection] Performing connection...", {
        server: server?.title,
        mode,
      })

      // Для custom режима сначала генерируем конфигурацию
      if (mode === "custom") {
        console.log("🔄 [useHomeConnection] Generating custom rule configuration...")
        await generateCustomRuleConfig()
      }

      // Выполняем подключение с новыми параметрами
      await connect(server.uri, mode)
      await refetchStatus()

      console.log("✅ [useHomeConnection] Connection completed successfully")
    },
    [generateCustomRuleConfig, connect, refetchStatus]
  )

  // Функция для выполнения реконнекта
  const performReconnect = useCallback(async () => {
    if (reconnectInProgressRef.current) {
      console.log("⏭️ [useHomeConnection] Reconnect already in progress, skipping")
      return
    }

    return withButtonLock(async () => {
      if (!selectedServer || !validateConnectionParams()) {
        console.log("❌ [useHomeConnection] Cannot reconnect - invalid parameters")
        return
      }

      try {
        reconnectInProgressRef.current = true
        setIsReconnecting(true)
        console.log("🔄 [useHomeConnection] Performing auto-reconnect...")

        // Используем принудительное переподключение для смены сервера
        await performForceReconnect(selectedServer, actualMode)

        console.log("✅ [useHomeConnection] Auto-reconnect completed successfully")
      } catch (error) {
        console.error("❌ [useHomeConnection] Auto-reconnect failed:", error)
        await refetchStatus()
        throw error
      } finally {
        setIsReconnecting(false)
        reconnectInProgressRef.current = false
      }
    })
  }, [
    selectedServer,
    validateConnectionParams,
    actualMode,
    performForceReconnect,
    refetchStatus,
    withButtonLock,
  ])

  // Автоматически выбираем первый сервер при изменении списка серверов или аутентификации
  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer) {
      console.log("🎯 [useHomeConnection] Auto-selecting first server:", servers[0].title)
      setSelectedServer(servers[0])
      prevServerRef.current = servers[0]
    }
  }, [servers, isAuthenticated, selectedServer])

  // Автоматически выбираем первый сервер при появлении аутентификации
  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer && !serversLoading) {
      console.log(
        "🔓 [useHomeConnection] User authenticated, auto-selecting server:",
        servers[0].title
      )
      setSelectedServer(servers[0])
      prevServerRef.current = servers[0]
    }
  }, [isAuthenticated, servers, selectedServer, serversLoading])

  // Эффект для автоматического реконнекта при изменении сервера или режима
  useEffect(() => {
    if (!isMountedRef.current) {
      // Пропускаем первый рендер
      isMountedRef.current = true
      prevServerRef.current = selectedServer
      prevRegimeRef.current = currentRegime
      return
    }

    // Пропускаем если нет активного подключения или выполняется какая-либо операция
    if (!status?.connected || isPowerButtonDisabled || isReconnecting) {
      prevServerRef.current = selectedServer
      prevRegimeRef.current = currentRegime
      return
    }

    const serverChanged = selectedServer?.id !== prevServerRef.current?.id
    const regimeChanged = currentRegime !== prevRegimeRef.current

    // Если изменился сервер или режим - выполняем реконнект
    if ((serverChanged || regimeChanged) && selectedServer) {
      console.log("🔄 [useHomeConnection] Triggering auto-reconnect due to:", {
        serverChanged,
        regimeChanged,
        previousServer: prevServerRef.current?.title,
        newServer: selectedServer?.title,
        previousRegime: prevRegimeRef.current,
        newRegime: currentRegime,
        isConnected: status.connected,
      })

      performReconnect()
    }

    // Обновляем предыдущие значения
    prevServerRef.current = selectedServer
    prevRegimeRef.current = currentRegime
  }, [
    selectedServer,
    currentRegime,
    status?.connected,
    isReconnecting,
    isPowerButtonDisabled,
    performReconnect,
  ])

  const handlePowerToggle = useCallback(async () => {
    await withButtonLock(async () => {
      if (status?.connected) {
        // Disconnect logic
        console.log("🔌 Disconnecting...")
        try {
          await disconnect()
          await refetchStatus()
        } catch (error) {
          console.error("❌ Disconnect failed:", error)
          await refetchStatus()
          throw error
        }
      } else {
        // Connect logic
        console.log("🔗 Attempting to connect...")

        if (!validateConnectionParams()) {
          console.error("❌ Connection validation failed:", validationError)
          throw new Error(validationError || "Connection validation failed")
        }

        console.log("✅ Connection params validated:", {
          server: selectedServer?.title,
          regime: currentRegime,
          actualMode,
        })

        try {
          await performConnection(selectedServer!, actualMode)
        } catch (error) {
          console.error("❌ Connection failed:", error)
          throw error
        }
      }
    })
  }, [
    status?.connected,
    validateConnectionParams,
    validationError,
    selectedServer,
    currentRegime,
    actualMode,
    disconnect,
    performConnection,
    refetchStatus,
    withButtonLock,
  ])

  const isConnecting = connecting || disconnecting || generatingCustomRule || isReconnecting

  // Кнопка disabled если: нет сервера, загружается статус, есть ошибка, не аутентифицирован, ИЛИ выполняется какая-либо операция
  const isDisabled =
    !selectedServer ||
    statusLoading ||
    !!validationError ||
    !isAuthenticated ||
    isPowerButtonDisabled

  return {
    selectedServer,
    setSelectedServer,
    validationError,
    connectionError,
    isConnecting,
    isDisabled,
    handlePowerToggle,
    status,
    isReconnecting,
  }
}
