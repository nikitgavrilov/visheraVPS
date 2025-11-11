import { useState, useEffect, useCallback } from "react"
import { getAppStatus, VisheraStatus } from "../../config/tauri.commands.config"

interface UseAppStatusReturn {
  status: VisheraStatus | null
  loading: boolean
  error: string | null
  refetch: () => Promise<void>
}

export const useAppStatus = (refreshInterval: number = 5000): UseAppStatusReturn => {
  const [status, setStatus] = useState<VisheraStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchStatus = useCallback(async (): Promise<void> => {
    try {
      setLoading(true)
      const appStatus = await getAppStatus()
      setStatus(appStatus)
      setError(null)
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "Unknown error"
      setError(errorMessage)
      console.error("❌ [useAppStatus] Failed to fetch status:", err)
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    fetchStatus()

    const interval = setInterval(fetchStatus, refreshInterval)
    return () => clearInterval(interval)
  }, [fetchStatus, refreshInterval])

  return {
    status,
    loading,
    error,
    refetch: fetchStatus,
  }
}
