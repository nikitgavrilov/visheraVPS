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

  const customRuleState = useAppSelector(state => state.customRule)
  const dispatchRedux = useAppDispatch()

  const prevServerRef = useRef<IServer | null>(null)
  const prevRegimeRef = useRef<Regime>(currentRegime)
  const isMountedRef = useRef(false)
  const reconnectInProgressRef = useRef(false)
  const abortControllerRef = useRef<AbortController | null>(null)
  const customRuleReconnectTimeoutRef = useRef<number | null>(null)

  const actualMode = useMemo((): ConnectionMode => {
    if (currentRegime === "custom ru" && isCustomModeActive()) {
      return "custom"
    }
    return currentRegime as ConnectionMode
  }, [currentRegime, isCustomModeActive])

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

  const withButtonLock = useCallback(
    async <T>(operation: () => Promise<T>): Promise<T> => {
      if (isPowerButtonDisabled) {
        console.log("🔒 [useHomeConnection] Button is already locked, ignoring request")
        throw new Error("Operation already in progress")
      }

      try {
        dispatch({ type: "SET_POWER_BUTTON_DISABLED", payload: true })
        return await operation()
      } finally {
        dispatch({ type: "SET_POWER_BUTTON_DISABLED", payload: false })
      }
    },
    [isPowerButtonDisabled]
  )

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
            console.error(`❌ [useHomeConnection] All connection attempts failed`)
            throw error
          }

          const delay = Math.min(1000 * Math.pow(2, attempt - 1), 10000)
          await new Promise(resolve => setTimeout(resolve, delay))
        }
      }
    },
    [connect]
  )

  const performForceReconnect = useCallback(
    async (server: IServer, mode: ConnectionMode) => {
      console.log("🔄 [useHomeConnection] Performing force reconnect...", {
        server: server?.title,
        mode,
      })

      abortControllerRef.current = new AbortController()
      const signal = abortControllerRef.current.signal

      try {
        console.log("🔌 [useHomeConnection] Disconnecting current connection...")
        await disconnect()

        if (signal.aborted) return
        await new Promise(resolve => setTimeout(resolve, 2000)) // Увеличенная задержка
        if (signal.aborted) return

        await refetchStatus()

        if (mode === "custom") {
          await generateCustomRuleConfig()
        }

        if (signal.aborted) return
        await new Promise(resolve => setTimeout(resolve, 1000))
        if (signal.aborted) return

        console.log("🔗 [useHomeConnection] Connecting to new server...")
        await connectWithRetry(server.uri, mode)
        await refetchStatus()

        console.log("✅ [useHomeConnection] Force reconnect completed successfully")
      } catch (error) {
        if (!signal.aborted) {
          console.error("❌ [useHomeConnection] Force reconnect failed:", error)
          await refetchStatus()
          throw error
        }
      }
    },
    [disconnect, connectWithRetry, generateCustomRuleConfig, refetchStatus]
  )

  const performConnection = useCallback(
    async (server: IServer, mode: ConnectionMode) => {
      console.log("🔄 [useHomeConnection] Performing connection...", {
        server: server?.title,
        mode,
      })

      abortControllerRef.current = new AbortController()
      const signal = abortControllerRef.current.signal

      if (mode === "custom") {
        await generateCustomRuleConfig()
      }

      if (signal.aborted) return
      await new Promise(resolve => setTimeout(resolve, 500))
      if (signal.aborted) return

      await connectWithRetry(server.uri, mode)
      if (signal.aborted) return

      await refetchStatus()
      console.log("✅ [useHomeConnection] Connection completed successfully")
    },
    [generateCustomRuleConfig, connectWithRetry, refetchStatus]
  )

  const performReconnect = useCallback(async () => {
    if (reconnectInProgressRef.current) return

    if (reconnectAttempts >= 2) {
      console.warn("🚫 [useHomeConnection] Max reconnect attempts reached")
      dispatch({ type: "SET_LAST_ERROR", payload: "Maximum reconnect attempts reached" })
      return
    }

    return withButtonLock(async () => {
      if (!selectedServer || !validateConnectionParams()) return

      try {
        reconnectInProgressRef.current = true
        dispatch({ type: "SET_RECONNECTING", payload: true })
        dispatch({ type: "INCREMENT_RECONNECT_ATTEMPTS" })

        await performForceReconnect(selectedServer, actualMode)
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

  const cancelOperations = useCallback(() => {
    if (abortControllerRef.current) {
      abortControllerRef.current.abort()
      abortControllerRef.current = null
    }
    if (customRuleReconnectTimeoutRef.current) {
      clearTimeout(customRuleReconnectTimeoutRef.current)
      customRuleReconnectTimeoutRef.current = null
    }
  }, [])

  const setSelectedServer = useCallback(
    (server: IServer | null) => {
      dispatch({ type: "SET_SERVER", payload: server })
      saveSelectedServer(server)
      if (server && validationError) {
        dispatch({ type: "SET_VALIDATION_ERROR", payload: null })
      }
    },
    [validationError, saveSelectedServer]
  )

  // Custom Rule Reconnect Logic
  useEffect(() => {
    if (customRuleState.needsReconnect && status?.connected && selectedServer && !isReconnecting) {
      console.log("🔄 [useHomeConnection] Custom rule changed, triggering reconnect")
      customRuleReconnectTimeoutRef.current = window.setTimeout(async () => {
        try {
          dispatch({ type: "SET_RECONNECTING", payload: true })
          await performForceReconnect(selectedServer, actualMode)
          dispatchRedux(clearReconnectFlag())
          dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
        } catch (error) {
          dispatchRedux(clearReconnectFlag())
        } finally {
          dispatch({ type: "SET_RECONNECTING", payload: false })
        }
      }, 1000)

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

  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer) {
      const savedServer = loadSelectedServer()
      const serverToSet = savedServer || servers[0]
      setSelectedServer(serverToSet)
      // Инициализируем ref сразу, чтобы избежать ложного реконнекта при моунте
      prevServerRef.current = serverToSet
    }
  }, [servers, isAuthenticated, selectedServer, setSelectedServer, loadSelectedServer])

  // FIX: Auto-Reconnect Logic
  useEffect(() => {
    let mounted = true

    const handleAutoReconnect = async () => {
      if (!mounted) return

      // Если мы НЕ подключены, или идет процесс, просто обновляем refs на текущие значения
      if (!status?.connected || isPowerButtonDisabled || isReconnecting) {
        prevServerRef.current = selectedServer
        prevRegimeRef.current = currentRegime
        return
      }

      // Важная проверка: Если prevServerRef пуст (первый запуск приложения),
      // но мы уже подключены, мы НЕ должны реконнектиться.
      // Мы просто синхронизируем состояние UI с фактом подключения.
      if (!prevServerRef.current && selectedServer) {
        console.log(
          "⚠️ [useHomeConnection] Initial state sync: Connected but no history. Skipping reconnect."
        )
        prevServerRef.current = selectedServer
        prevRegimeRef.current = currentRegime
        return
      }

      const serverChanged = selectedServer?.id !== prevServerRef.current?.id
      const regimeChanged = currentRegime !== prevRegimeRef.current

      if ((serverChanged || regimeChanged) && selectedServer) {
        console.log("🔄 [useHomeConnection] Triggering auto-reconnect due to change:", {
          serverChanged,
          regimeChanged,
          from: prevServerRef.current?.title,
          to: selectedServer.title,
        })

        try {
          await performReconnect()
        } catch (error) {
          console.error("❌ [useHomeConnection] Auto-reconnect failed:", error)
        }
      }

      prevServerRef.current = selectedServer
      prevRegimeRef.current = currentRegime
    }

    if (!isMountedRef.current) {
      isMountedRef.current = true
      // При первом маунте просто устанавливаем refs, не запуская логику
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

  useEffect(() => {
    if (status?.connected) {
      dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
    }
  }, [status?.connected])

  useEffect(() => {
    return () => {
      cancelOperations()
    }
  }, [cancelOperations])

  const handlePowerToggle = useCallback(async () => {
    await withButtonLock(async () => {
      if (status?.connected) {
        try {
          console.log("🔌 Disconnecting...")
          await disconnect()
          await refetchStatus()
          dispatch({ type: "RESET_RECONNECT_ATTEMPTS" })
        } catch (error) {
          console.error("❌ Disconnect failed:", error)
          await refetchStatus()
          throw error
        }
      } else {
        if (!validateConnectionParams()) {
          throw new Error(validationError || "Connection validation failed")
        }
        try {
          console.log("🔗 Attempting to connect...")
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
