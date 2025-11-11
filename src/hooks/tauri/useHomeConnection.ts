import { useState, useCallback, useMemo, useEffect } from "react"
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

  const { connect, disconnect, connecting, disconnecting, connectionError } = useConnection()
  const { status, loading: statusLoading, refetch: refetchStatus } = useAppStatus()
  const {
    generateCustomRuleConfig,
    isCustomModeActive,
    generating: generatingCustomRule,
  } = useCustomRule()
  const { servers, loading: serversLoading } = useServers()
  const { isAuthenticated } = useAuth()

  // Автоматически выбираем первый сервер при изменении списка серверов или аутентификации
  useEffect(() => {
    if (isAuthenticated && servers.length > 0 && !selectedServer) {
      console.log("🎯 [useHomeConnection] Auto-selecting first server:", servers[0].title)
      setSelectedServer(servers[0])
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
    }
  }, [isAuthenticated, servers, selectedServer, serversLoading])

  const actualMode = useMemo((): "rule" | "global" | "custom" => {
    if (currentRegime === "rule" && isCustomModeActive()) {
      return "custom"
    }
    return currentRegime as "rule" | "global" | "custom"
  }, [currentRegime, isCustomModeActive])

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

  const handlePowerToggle = useCallback(async () => {
    if (status?.connected) {
      // Disconnect logic
      console.log("🔌 Disconnecting...")
      try {
        await disconnect()
        await refetchStatus()
      } catch (error) {
        console.error("❌ Disconnect failed:", error)
        await refetchStatus()
      }
    } else {
      // Connect logic
      console.log("🔗 Attempting to connect...")

      if (!validateConnectionParams()) {
        console.error("❌ Connection validation failed:", validationError)
        return
      }

      console.log("✅ Connection params validated:", {
        server: selectedServer?.title,
        regime: currentRegime,
        actualMode,
      })

      try {
        if (actualMode === "custom") {
          console.log("🔄 Generating custom rule configuration...")
          await generateCustomRuleConfig()
        }

        await connect(selectedServer!.uri, actualMode)
        await refetchStatus()
      } catch (error) {
        console.error("❌ Connection failed:", error)
        await refetchStatus()
      }
    }
  }, [
    status?.connected,
    validateConnectionParams,
    validationError,
    selectedServer,
    currentRegime,
    actualMode,
    disconnect,
    connect,
    refetchStatus,
    generateCustomRuleConfig,
  ])

  const isConnecting = connecting || disconnecting || generatingCustomRule
  const isDisabled = !selectedServer || statusLoading || !!validationError || !isAuthenticated

  return {
    selectedServer,
    setSelectedServer,
    validationError,
    connectionError,
    isConnecting,
    isDisabled,
    handlePowerToggle,
    status,
  }
}
