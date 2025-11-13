import { useState, useCallback } from "react"
import { connect, disconnect, VisheraStatus } from "../../config/tauri.commands.config"

type ConnectionError = string | null

const isAlreadyStoppedError = (error: string): boolean => {
  return error.includes("Vishera is not running") || error.includes("not running")
}

const validateUri = (uri: string): void => {
  if (!uri || uri.trim() === "") {
    throw new Error("URI cannot be empty")
  }

  if (!uri.startsWith("vless://")) {
    throw new Error('Invalid URI format. URI must start with "vless://"')
  }
}

export const useConnection = () => {
  const [connecting, setConnecting] = useState(false)
  const [disconnecting, setDisconnecting] = useState(false)
  const [connectionError, setConnectionError] = useState<ConnectionError>(null)

  const handleConnect = useCallback(
    async (uri: string, mode: "rule" | "global" | "custom"): Promise<VisheraStatus> => {
      try {
        setConnecting(true)
        setConnectionError(null)

        console.log("🔄 [useConnection] Attempting to connect:", {
          uri: `${uri.substring(0, 50)}...`,
          mode,
        })

        validateUri(uri)

        // Уменьшено время ожидания для connect команды
        const result = await Promise.race([
          connect(uri, mode),
          new Promise<VisheraStatus>(
            (_, reject) => setTimeout(() => reject(new Error("Connection timeout")), 10000) // 10 секунд таймаут
          ),
        ])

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
    },
    []
  )

  const handleDisconnect = useCallback(async (): Promise<VisheraStatus> => {
    try {
      setDisconnecting(true)
      console.log("🔄 [useConnection] Attempting to disconnect")

      // Уменьшено время ожидания для disconnect команды
      const result = await Promise.race([
        disconnect(),
        new Promise<VisheraStatus>(
          (_, reject) => setTimeout(() => reject(new Error("Disconnect timeout")), 5000) // 5 секунд таймаут
        ),
      ])

      console.log("✅ [useConnection] Disconnect result:", result)

      return result
    } catch (err) {
      const error = err instanceof Error ? err.message : "Disconnect failed"
      console.error("❌ [useConnection] Disconnect error:", err)

      if (isAlreadyStoppedError(error)) {
        console.log("ℹ️ [useConnection] Vishera already stopped, ignoring error")
        return {
          running: false,
          connected: false,
          pid: undefined,
          interface: undefined,
          diagnostics: "Already disconnected",
        } as VisheraStatus
      }

      setConnectionError(error)
      throw err
    } finally {
      setDisconnecting(false)
    }
  }, [])

  const clearError = useCallback(() => {
    setConnectionError(null)
  }, [])

  return {
    connecting,
    disconnecting,
    connectionError,
    connect: handleConnect,
    disconnect: handleDisconnect,
    clearError,
  }
}
