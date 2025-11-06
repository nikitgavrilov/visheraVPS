import { useState, useEffect } from "react"
import { getAppStatus, VisheraStatus } from "../../config/tauri.commands.config"

export const useAppStatus = (refreshInterval = 5000) => {
  const [status, setStatus] = useState<VisheraStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchStatus = async () => {
    try {
      setLoading(true)
      const appStatus = await getAppStatus()
      setStatus(appStatus)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : "Unknown error")
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    fetchStatus()

    const interval = setInterval(fetchStatus, refreshInterval)
    return () => clearInterval(interval)
  }, [refreshInterval])

  return { status, loading, error, refetch: fetchStatus }
}
