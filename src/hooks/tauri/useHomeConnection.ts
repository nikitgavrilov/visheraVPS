// hooks/tauri/useHomeConnection.ts
import { useCallback, useMemo, useEffect, useRef, useReducer } from "react"
import { IServer } from "../../types/IServer"
import { Regime } from "../../types/IRegime"
import { ConnectionMode } from "../../config/tauri.commands.config"
import { useConnection } from "../../hooks/tauri/useConnection"
import { useAppStatus } from "../../hooks/tauri/useAppStatus"
import { useCustomRule } from "../../hooks/tauri/useCustomRule"
import { useServers } from "../useServers"
import { useAuth } from "../../hooks/tauri/useAuth"
import { useAppSelector, useAppDispatch } from "../../store/hooks"
import { clearReconnectFlag } from "../../store/slices/customRule.slice"

interface HomeConnectionState {
  selectedServer: IServer | null
  validationError: string | null
  isReconnecting: boolean
  isPowerButtonDisabled: boolean
  connectionAttempts: number
  lastConnectionError: string | null
  reconnectAttempts: number
}

type HomeConnectionAction =
  | { type: "SET_SERVER"; payload: IServer | null }
  | { type: "SET_VALIDATION_ERROR"; payload: string | null }
  | { type: "SET_RECONNECTING"; payload: boolean }
  | { type: "SET_POWER_BUTTON_DISABLED"; payload: boolean }
  | { type: "INCREMENT_ATTEMPTS" }
  | { type: "RESET_ATTEMPTS" }
  | { type: "SET_LAST_ERROR"; payload: string | null }
  | { type: "INCREMENT_RECONNECT_ATTEMPTS" }
  | { type: "RESET_RECONNECT_ATTEMPTS" }
  | { type: "RESET_STATE" }

const initialState: HomeConnectionState = {
  selectedServer: null,
  validationError: null,
  isReconnecting: false,
  isPowerButtonDisabled: false,
  connectionAttempts: 0,
  lastConnectionError: null,
  reconnectAttempts: 0,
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
    case "INCREMENT_RECONNECT_ATTEMPTS":
      return { ...state, reconnectAttempts: state.reconnectAttempts + 1 }
    case "RESET_RECONNECT_ATTEMPTS":
      return { ...state, reconnectAttempts: 0 }
    case "RESET_STATE":
      return initialState
    default:
      return state
  }
}

// Ключ для сохранения выбранного сервера в localStorage
const SELECTED_SERVER_STORAGE_KEY = "selected-server-id"

export const useHomeConnection = (currentRegime: Regime) => {
  const [state, dispatch] = useReducer(homeConnectionReducer, initialState)
  const {
    selectedServer,
    validationError,
    isReconnecting,
    isPowerButtonDisabled,
    connectionAttempts,
    lastConnectionError,
    reconnectAttempts,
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

  // Redux state для отслеживания изменений custom rule
  const customRuleState = useAppSelector(state => state.customRule)
  const dispatchRedux = useAppDispatch()

  // Refs для отслеживания предыдущих значений и предотвращения циклических вызовов
  const prevServerRef = useRef<IServer | null>(null)
  const prevRegimeRef = useRef<Regime>(currentRegime)
  const isMountedRef = useRef(false)
  const reconnectInProgressRef = useRef(false)
  const abortControllerRef = useRef<AbortController | null>(null)
  const customRuleReconnectTimeoutRef = useRef<number | null>(null)

  // Вычисляем actualMode с помощью useMemo
  const actualMode = useMemo((): ConnectionMode => {
    if (currentRegime === "custom ru" && isCustomModeActive()) {
      return "custom"
    }
    return currentRegime as ConnectionMode
  }, [currentRegime, isCustomModeActive])

  // Функция для загрузки сохраненного сервера из localStorage
  const loadSelectedServer = useCallback((): IServer | null => {
    try {
      const savedServerId = localStorage.getItem(SELECTED_SERVER_STORAGE_KEY)
      if (savedServerId && servers.length > 0) {
        const savedServer = servers.find(server => server.id === savedServerId)
        return savedServer || null
      }
    } catch (error) {
      console.error("Error loading selected server from storage:", error)
    }
    return null
  }, [servers])

  // Функция для сохранения выбранного сервера в localStorage
  const saveSelectedServer = useCallback((server: IServer | null) => {
    try {
      if (server) {
        localStorage.setItem(SELECTED_SERVER_STORAGE_KEY, server.id.toString())
      } else {
        localStorage.removeItem(SELECTED_SERVER_STORAGE_KEY)
      }
    } catch (error) {
      console.error("Error saving selected server to storage:", error)
    }
  }, [])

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
    async (uri: string, mode: ConnectionMode, maxRetries = 3) => {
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

          // Экспоненциальная задержка между попытками
          const delay = Math.min(1000 * Math.pow(2, attempt - 1), 10000)
          console.log(`⏳ [useHomeConnection] Retrying in ${delay}ms...`)
          await new Promise(resolve => setTimeout(resolve, delay))
        }
      }
    },
    [connect]
  )

  // Функция для принудительного переподключения с отключением и подключением
  const performForceReconnect = useCallback(
    async (server: IServer, mode: ConnectionMode) => {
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

        // Увеличиваем задержку для стабильности
        console.log("⏳ [useHomeConnection] Waiting for disconnect to complete...")
        await new Promise(resolve => setTimeout(resolve, 2000))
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

        // Добавляем дополнительную задержку перед подключением
        console.log("⏳ [useHomeConnection] Waiting before establishing new connection...")
        await new Promise(resolve => setTimeout(resolve, 1000))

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

  // Основная функция для выполнения подключения
  const performConnection = useCallback(
    async (server: IServer, mode: ConnectionMode) => {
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

      // Добавляем задержку перед подключением для стабильности
      console.log("⏳ [useHomeConnection] Waiting before establishing connection...")
      await new Promise(resolve => setTimeout(resolve, 500))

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

    // Проверяем лимит попыток реконнекта
    if (reconnectAttempts >= 2) {
      console.warn("🚫 [useHomeConnection] Max reconnect attempts reached, skipping")
      dispatch({ type: "SET_LAST_ERROR", payload: "Maximum reconnect attempts reached" })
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
        dispatch({ type: "INCREMENT_RECONNECT_ATTEMPTS" })

        console.log("🔄 [useHomeConnection] Performing auto-reconnect...")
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
    reconnectAttempts,
  ])

  // Функция для отмены операций
  const cancelOperations = useCallback(() => {
    if (abortControllerRef.current) {
      console.log("⏹️ [useHomeConnection] Cancelling ongoing operations")
      abortControllerRef.current.abort()
      abortControllerRef.current = null
    }

    if (customRuleReconnectTimeoutRef.current) {
      clearTimeout(customRuleReconnectTimeoutRef.current)
      customRuleReconnectTimeoutRef.current = null
    }
  }, [])

  // Установка сервера с валидацией и сохранением
  const setSelectedServer = useCallback(
    (server: IServer | null) => {
      dispatch({ type: "SET_SERVER", payload: server })
      // Сохраняем выбранный сервер
      saveSelectedServer(server)
      // Сбрасываем ошибки при смене сервера
      if (server && validationError) {
        dispatch({ type: "SET_VALIDATION_ERROR", payload: null })
      }
    },
    [validationError, saveSelectedServer]
  )

  // Эффект для обработки изменений custom rule из Redux store
  useEffect(() => {
    if (customRuleState.needsReconnect && status?.connected && selectedServer && !isReconnecting) {
      console.log("🔄 [useHomeConnection] Custom rule changed, triggering reconnect")

      // Используем таймаут для задержки реконнекта
      customRuleReconnectTimeoutRef.current = window.setTimeout(async () => {
        try {
          dispatch({ type: "SET_RECONNECTING", payload: true })
          await performForceReconnect(selectedServer, actualMode)
          dispatchRedux(clearReconnectFlag())
          dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
          console.log("✅ [useHomeConnection] Custom rule reconnect completed")
        } catch (error) {
          console.error("❌ [useHomeConnection] Custom rule reconnect failed:", error)
          // В случае ошибки все равно сбрасываем флаг, чтобы избежать бесконечных попыток
          dispatchRedux(clearReconnectFlag())
        } finally {
          dispatch({ type: "SET_RECONNECTING", payload: false })
        }
      }, 1000) // Задержка 1 секунда перед началом реконнекта

      return () => {
        if (customRuleReconnectTimeoutRef.current) {
          clearTimeout(customRuleReconnectTimeoutRef.current)
          customRuleReconnectTimeoutRef.current = null
        }
      }
    }
  }, [
    customRuleState.needsReconnect,
    status?.connected,
    selectedServer,
    actualMode,
    dispatchRedux,
    performForceReconnect,
    isReconnecting,
  ])

  // Загрузка сохраненного сервера при монтировании и изменении списка серверов
  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer) {
      const savedServer = loadSelectedServer()
      if (savedServer) {
        console.log("🎯 [useHomeConnection] Restoring saved server:", savedServer.title)
        setSelectedServer(savedServer)
        prevServerRef.current = savedServer
      } else {
        console.log("🎯 [useHomeConnection] Auto-selecting first server:", servers[0].title)
        setSelectedServer(servers[0])
        prevServerRef.current = servers[0]
      }
    }
  }, [servers, isAuthenticated, selectedServer, setSelectedServer, loadSelectedServer])

  // Автоматически выбираем первый сервер при появлении аутентификации
  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer && !serversLoading) {
      const savedServer = loadSelectedServer()
      if (savedServer) {
        console.log(
          "🔓 [useHomeConnection] User authenticated, restoring saved server:",
          savedServer.title
        )
        setSelectedServer(savedServer)
        prevServerRef.current = savedServer
      } else {
        console.log(
          "🔓 [useHomeConnection] User authenticated, auto-selecting server:",
          servers[0].title
        )
        setSelectedServer(servers[0])
        prevServerRef.current = servers[0]
      }
    }
  }, [
    isAuthenticated,
    servers,
    selectedServer,
    serversLoading,
    setSelectedServer,
    loadSelectedServer,
  ])

  // Эффект для автоматического реконнекта при изменении сервера или режима
  useEffect(() => {
    let mounted = true

    const handleAutoReconnect = async () => {
      if (!mounted) return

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

  // Сброс счетчика реконнектов при успешном подключении
  useEffect(() => {
    if (status?.connected) {
      dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
    }
  }, [status?.connected])

  // Очистка при размонтировании
  useEffect(() => {
    return () => {
      cancelOperations()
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
          dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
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
          dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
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
    reconnectAttempts,
  }
}
