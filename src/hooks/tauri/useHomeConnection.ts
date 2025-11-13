import { useCallback, useMemo, useEffect, useRef, useReducer } from "react"
import { IServer } from "../../types/IServer"
import { Regime } from "../../types/IRegime"
import { useConnection } from "../../hooks/tauri/useConnection"
import { useAppStatus } from "../../hooks/tauri/useAppStatus"
import { useCustomRule } from "../../hooks/tauri/useCustomRule"
import { useServers } from "../useServers"
import { useAuth } from "../../hooks/tauri/useAuth"

interface HomeConnectionState {
  selectedServer: IServer | null
  validationError: string | null
  isReconnecting: boolean
  isPowerButtonDisabled: boolean
  connectionAttempts: number
  lastConnectionError: string | null
}

type HomeConnectionAction =
  | { type: "SET_SERVER"; payload: IServer | null }
  | { type: "SET_VALIDATION_ERROR"; payload: string | null }
  | { type: "SET_RECONNECTING"; payload: boolean }
  | { type: "SET_POWER_BUTTON_DISABLED"; payload: boolean }
  | { type: "INCREMENT_ATTEMPTS" }
  | { type: "RESET_ATTEMPTS" }
  | { type: "SET_LAST_ERROR"; payload: string | null }
  | { type: "RESET_STATE" }

const initialState: HomeConnectionState = {
  selectedServer: null,
  validationError: null,
  isReconnecting: false,
  isPowerButtonDisabled: false,
  connectionAttempts: 0,
  lastConnectionError: null,
}

const homeConnectionReducer = (
  state: HomeConnectionState,
  action: HomeConnectionAction
): HomeConnectionState => {
  switch (action.type) {
    case "SET_SERVER":
      return { ...state, selectedServer: action.payload }
    case "SET_VALIDATION_ERROR":
      return { ...state, validationError: action.payload }
    case "SET_RECONNECTING":
      return { ...state, isReconnecting: action.payload }
    case "SET_POWER_BUTTON_DISABLED":
      return { ...state, isPowerButtonDisabled: action.payload }
    case "INCREMENT_ATTEMPTS":
      return { ...state, connectionAttempts: state.connectionAttempts + 1 }
    case "RESET_ATTEMPTS":
      return { ...state, connectionAttempts: 0 }
    case "SET_LAST_ERROR":
      return { ...state, lastConnectionError: action.payload }
    case "RESET_STATE":
      return initialState
    default:
      return state
  }
}

export const useHomeConnection = (currentRegime: Regime) => {
  const [state, dispatch] = useReducer(homeConnectionReducer, initialState)
  const {
    selectedServer,
    validationError,
    isReconnecting,
    isPowerButtonDisabled,
    connectionAttempts,
    lastConnectionError,
  } = state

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
  const abortControllerRef = useRef<AbortController | null>(null)
  const isInitialMountRef = useRef(true) // Новый ref для отслеживания первоначального монтирования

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
      dispatch({ type: "SET_VALIDATION_ERROR", payload: "No server selected" })
      return false
    }

    if (!selectedServer.uri) {
      dispatch({ type: "SET_VALIDATION_ERROR", payload: "Selected server has no URI" })
      return false
    }

    if (!selectedServer.uri.startsWith("vless://")) {
      dispatch({
        type: "SET_VALIDATION_ERROR",
        payload: "Invalid server URI format. Must start with 'vless://'",
      })
      return false
    }

    if (!currentRegime) {
      dispatch({ type: "SET_VALIDATION_ERROR", payload: "No regime selected" })
      return false
    }

    if (actualMode === "custom" && !isCustomModeActive()) {
      dispatch({ type: "SET_VALIDATION_ERROR", payload: "Custom rule configuration is not active" })
      return false
    }

    dispatch({ type: "SET_VALIDATION_ERROR", payload: null })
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
        dispatch({ type: "SET_POWER_BUTTON_DISABLED", payload: true })
        console.log("🔒 [useHomeConnection] Locking power button")
        return await operation()
      } finally {
        dispatch({ type: "SET_POWER_BUTTON_DISABLED", payload: false })
        console.log("🔓 [useHomeConnection] Unlocking power button")
      }
    },
    [isPowerButtonDisabled]
  )

  // Функция для подключения с повторными попытками
  const connectWithRetry = useCallback(
    async (
      uri: string,
      mode: "rule" | "global" | "custom",
      maxRetries = 2 // Уменьшено количество попыток
    ) => {
      for (let attempt = 1; attempt <= maxRetries; attempt++) {
        try {
          console.log(`🔄 [useHomeConnection] Connection attempt ${attempt}/${maxRetries}`)
          const result = await connect(uri, mode)
          dispatch({ type: "RESET_ATTEMPTS" })
          dispatch({ type: "SET_LAST_ERROR", payload: null })
          return result
        } catch (error) {
          const errorMessage = error instanceof Error ? error.message : "Connection failed"
          dispatch({ type: "INCREMENT_ATTEMPTS" })
          dispatch({ type: "SET_LAST_ERROR", payload: errorMessage })

          if (attempt === maxRetries) {
            console.error(
              `❌ [useHomeConnection] All connection attempts failed after ${maxRetries} retries`
            )
            throw error
          }

          // Уменьшена экспоненциальная задержка между попытками
          const delay = Math.min(500 * Math.pow(2, attempt - 1), 3000) // Максимум 3 секунды вместо 10
          console.log(`⏳ [useHomeConnection] Retrying in ${delay}ms...`)
          await new Promise(resolve => setTimeout(resolve, delay))
        }
      }
    },
    [connect]
  )

  // Функция для принудительного переподключения с отключением и подключением
  const performForceReconnect = useCallback(
    async (server: IServer, mode: "rule" | "global" | "custom") => {
      console.log("🔄 [useHomeConnection] Performing force reconnect...", {
        server: server?.title,
        mode,
      })

      // Создаем новый AbortController для отмены операций
      abortControllerRef.current = new AbortController()
      const signal = abortControllerRef.current.signal

      try {
        // Сначала отключаем текущее соединение
        console.log("🔌 [useHomeConnection] Disconnecting current connection...")
        await disconnect()

        // Проверяем не была ли операция отменена
        if (signal.aborted) {
          console.log("⏹️ [useHomeConnection] Operation aborted during disconnect")
          return
        }

        // Уменьшено время ожидания после отключения
        await new Promise(resolve => setTimeout(resolve, 300)) // 300ms вместо 1000ms
        if (signal.aborted) {
          console.log("⏹️ [useHomeConnection] Operation aborted after disconnect")
          return
        }

        await refetchStatus()

        // Для custom режима генерируем конфигурацию
        if (mode === "custom") {
          console.log("🔄 [useHomeConnection] Generating custom rule configuration...")
          await generateCustomRuleConfig()
        }

        if (signal.aborted) {
          console.log("⏹️ [useHomeConnection] Operation aborted before connect")
          return
        }

        // Подключаемся к новому серверу с повторными попытками
        console.log("🔗 [useHomeConnection] Connecting to new server...")
        await connectWithRetry(server.uri, mode)
        await refetchStatus()

        console.log("✅ [useHomeConnection] Force reconnect completed successfully")
      } catch (error) {
        if (signal.aborted) {
          console.log("⏹️ [useHomeConnection] Operation aborted")
          return
        }
        console.error("❌ [useHomeConnection] Force reconnect failed:", error)
        await refetchStatus()
        throw error
      }
    },
    [disconnect, connectWithRetry, generateCustomRuleConfig, refetchStatus]
  )

  // Основная функция для выполнения подключения (для обычного подключения)
  const performConnection = useCallback(
    async (server: IServer, mode: "rule" | "global" | "custom") => {
      console.log("🔄 [useHomeConnection] Performing connection...", {
        server: server?.title,
        mode,
      })

      abortControllerRef.current = new AbortController()
      const signal = abortControllerRef.current.signal

      // Для custom режима сначала генерируем конфигурацию
      if (mode === "custom") {
        console.log("🔄 [useHomeConnection] Generating custom rule configuration...")
        await generateCustomRuleConfig()
      }

      if (signal.aborted) {
        console.log("⏹️ [useHomeConnection] Operation aborted before connect")
        return
      }

      // Выполняем подключение с новыми параметрами и повторными попытками
      await connectWithRetry(server.uri, mode)

      if (signal.aborted) {
        console.log("⏹️ [useHomeConnection] Operation aborted after connect")
        return
      }

      await refetchStatus()

      console.log("✅ [useHomeConnection] Connection completed successfully")
    },
    [generateCustomRuleConfig, connectWithRetry, refetchStatus]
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
        dispatch({ type: "SET_RECONNECTING", payload: true })
        console.log("🔄 [useHomeConnection] Performing auto-reconnect...")

        // Используем принудительное переподключение для смены сервера
        await performForceReconnect(selectedServer, actualMode)

        console.log("✅ [useHomeConnection] Auto-reconnect completed successfully")
      } catch (error) {
        console.error("❌ [useHomeConnection] Auto-reconnect failed:", error)
        await refetchStatus()
        throw error
      } finally {
        dispatch({ type: "SET_RECONNECTING", payload: false })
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

  // Функция для отмены операций
  const cancelOperations = useCallback(() => {
    if (abortControllerRef.current) {
      console.log("⏹️ [useHomeConnection] Cancelling ongoing operations")
      abortControllerRef.current.abort()
      abortControllerRef.current = null
    }
  }, [])

  // Установка сервера с валидацией
  const setSelectedServer = useCallback(
    (server: IServer | null) => {
      dispatch({ type: "SET_SERVER", payload: server })
      // Сбрасываем ошибки при смене сервера
      if (server && state.validationError) {
        dispatch({ type: "SET_VALIDATION_ERROR", payload: null })
      }
    },
    [state.validationError]
  )

  // Автоматически выбираем первый сервер при изменении списка серверов или аутентификации
  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer) {
      console.log("🎯 [useHomeConnection] Auto-selecting first server:", servers[0].title)
      setSelectedServer(servers[0])
      prevServerRef.current = servers[0]
    }
  }, [servers, isAuthenticated, selectedServer, setSelectedServer])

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
  }, [isAuthenticated, servers, selectedServer, serversLoading, setSelectedServer])

  // Эффект для автоматического реконнекта при изменении сервера или режима
  useEffect(() => {
    let mounted = true

    const handleAutoReconnect = async () => {
      if (!mounted) return

      // Пропускаем реконнект на первоначальном монтировании компонента
      if (isInitialMountRef.current) {
        console.log("🚫 [useHomeConnection] Skipping auto-reconnect on initial mount")
        isInitialMountRef.current = false
        prevServerRef.current = selectedServer
        prevRegimeRef.current = currentRegime
        return
      }

      const serverChanged = selectedServer?.id !== prevServerRef.current?.id
      const regimeChanged = currentRegime !== prevRegimeRef.current

      // Пропускаем если нет активного подключения или выполняется какая-либо операция
      if (!status?.connected || isPowerButtonDisabled || isReconnecting) {
        prevServerRef.current = selectedServer
        prevRegimeRef.current = currentRegime
        return
      }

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

        try {
          await performReconnect()
        } catch (error) {
          console.error("❌ [useHomeConnection] Auto-reconnect failed:", error)
        }
      }

      // Обновляем предыдущие значения
      prevServerRef.current = selectedServer
      prevRegimeRef.current = currentRegime
    }

    if (!isMountedRef.current) {
      // Пропускаем первый рендер
      isMountedRef.current = true
      prevServerRef.current = selectedServer
      prevRegimeRef.current = currentRegime
    } else {
      handleAutoReconnect()
    }

    return () => {
      mounted = false
    }
  }, [
    selectedServer,
    currentRegime,
    status?.connected,
    isReconnecting,
    isPowerButtonDisabled,
    performReconnect,
  ])

  // Очистка при размонтировании
  useEffect(() => {
    return () => {
      cancelOperations()
      // Сбрасываем флаг первоначального монтирования при размонтировании компонента
      isInitialMountRef.current = true
    }
  }, [cancelOperations])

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
    connectionError: connectionError || lastConnectionError,
    isConnecting,
    isDisabled,
    handlePowerToggle,
    status,
    isReconnecting,
    connectionAttempts,
    cancelOperations,
  }
}
