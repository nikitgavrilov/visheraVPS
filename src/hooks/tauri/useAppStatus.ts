// hooks/tauri/useAppStatus.ts
import { useState, useEffect, useCallback, useRef } from "react"
import { getAppStatus, VisheraStatus } from "../../config/tauri.commands.config"

interface UseAppStatusReturn {
  status: VisheraStatus | null
  loading: boolean
  error: string | null
  refetch: () => Promise<void>
  stopPolling: () => void
  startPolling: () => void
}

export const useAppStatus = (refreshInterval: number = 10000): UseAppStatusReturn => {
  const [status, setStatus] = useState<VisheraStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [isPolling, setIsPolling] = useState(true)
  const retryCountRef = useRef(0)
  const maxRetries = 3

  const fetchStatus = useCallback(async (isRetry: boolean = false): Promise<void> => {
    if (!isPolling && !isRetry) return

    try {
      setLoading(true)
      const appStatus = await getAppStatus()
      setStatus(appStatus)
      setError(null)
      retryCountRef.current = 0 // Сброс счетчика при успешном запросе
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "Unknown error"
      
      retryCountRef.current += 1
      
      if (retryCountRef.current <= maxRetries) {
        console.warn(`⚠️ [useAppStatus] Attempt ${retryCountRef.current}/${maxRetries} failed, retrying...`)
        // Экспоненциальная задержка для повторных попыток
        const delay = Math.min(1000 * Math.pow(2, retryCountRef.current - 1), 10000)
        await new Promise(resolve => setTimeout(resolve, delay))
        return fetchStatus(true)
      } else {
        setError(errorMessage)
        console.error("❌ [useAppStatus] Failed to fetch status after retries:", err)
      }
    } finally {
      setLoading(false)
    }
  }, [isPolling])

  const stopPolling = useCallback(() => {
    console.log("⏸️ [useAppStatus] Stopping status polling")
    setIsPolling(false)
  }, [])

  const startPolling = useCallback(() => {
    console.log("▶️ [useAppStatus] Starting status polling")
    setIsPolling(true)
    retryCountRef.current = 0
  }, [])

  useEffect(() => {
    fetchStatus()

    if (!isPolling) return

    const interval = setInterval(fetchStatus, refreshInterval)
    return () => clearInterval(interval)
  }, [fetchStatus, refreshInterval, isPolling])

  // Автоматически останавливаем опрос когда приложение неактивно
  useEffect(() => {
    const handleVisibilityChange = () => {
      if (document.hidden) {
        stopPolling()
      } else {
        startPolling()
      }
    }

    document.addEventListener('visibilitychange', handleVisibilityChange)
    
    return () => {
      document.removeEventListener('visibilitychange', handleVisibilityChange)
    }
  }, [stopPolling, startPolling])

  return {
    status,
    loading,
    error,
    refetch: () => fetchStatus(),
    stopPolling,
    startPolling,
  }
}