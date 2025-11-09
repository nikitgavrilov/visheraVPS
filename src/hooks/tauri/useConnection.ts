// hooks/tauri/useConnection.ts
import { useState } from "react"
import { connect, disconnect, VisheraStatus } from "../../config/tauri.commands.config"

export const useConnection = () => {
  const [connecting, setConnecting] = useState(false)
  const [disconnecting, setDisconnecting] = useState(false)
  const [connectionError, setConnectionError] = useState<string | null>(null)

  const handleConnect = async (uri: string, mode: "rule" | "global" | "custom") => {
    try {
      setConnecting(true)
      setConnectionError(null)

      console.log("🔄 [useConnection] Attempting to connect:", { uri, mode })

      const result: VisheraStatus = await connect(uri, mode)
      console.log("✅ [useConnection] Connect result:", result)

      return result
    } catch (err) {
      const error = err instanceof Error ? err.message : "Connection failed"
      console.error("❌ [useConnection] Connect error:", err)
      setConnectionError(error)
      throw err
    } finally {
      setConnecting(false)
    }
  }

  const handleDisconnect = async () => {
    try {
      setDisconnecting(true)
      console.log("🔄 [useConnection] Attempting to disconnect")

      const result: VisheraStatus = await disconnect()
      console.log("✅ [useConnection] Disconnect result:", result)

      return result
    } catch (err) {
      const error = err instanceof Error ? err.message : "Disconnect failed"
      console.error("❌ [useConnection] Disconnect error:", err)
      setConnectionError(error)
      throw err
    } finally {
      setDisconnecting(false)
    }
  }

  return {
    connecting,
    disconnecting,
    connectionError,
    connect: handleConnect,
    disconnect: handleDisconnect,
    clearError: () => setConnectionError(null),
  }
}
