import { useState } from "react"
import { connect, disconnect, VisheraStatus } from "../../config/tauri.commands.config"

export const useConnection = () => {
  const [connecting, setConnecting] = useState(false)
  const [disconnecting, setDisconnecting] = useState(false)
  const [connectionError, setConnectionError] = useState<string | null>(null)

  const handleConnect = async (uri: string, mode: string) => {
    try {
      setConnecting(true)
      setConnectionError(null)
      const result: VisheraStatus = await connect(uri, mode)
      return result
    } catch (err) {
      const error = err instanceof Error ? err.message : "Connection failed"
      setConnectionError(error)
      throw err
    } finally {
      setConnecting(false)
    }
  }

  const handleDisconnect = async () => {
    try {
      setDisconnecting(true)
      const result: VisheraStatus = await disconnect()
      return result
    } catch (err) {
      const error = err instanceof Error ? err.message : "Disconnect failed"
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
