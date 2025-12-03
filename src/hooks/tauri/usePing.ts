// hooks/tauri/usePing.ts
import { useState, useEffect, useRef, useCallback } from "react"
import { pingServerEndpoint } from "../../config/tauri.commands.config"

export const usePing = (uri: string, refreshInterval: number = 3000) => {
  const [ping, setPing] = useState<number | null>(null)
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [retryCount, setRetryCount] = useState(0)

  const intervalRef = useRef<number | null>(null)
  const isMountedRef = useRef(true)
  const lastPingTimeRef = useRef<number>(0)

  // --- ИСПРАВЛЕНИЕ: Сброс состояния при смене URI ---
  useEffect(() => {
    setPing(null) // Мгновенно убираем старый пинг
    setError(null) // Убираем старые ошибки
    setRetryCount(0) // Сбрасываем счетчик попыток
    lastPingTimeRef.current = 0 // Сбрасываем время, чтобы замер начался мгновенно

    // Мы НЕ ставим setLoading(true) здесь, чтобы не блокировать
    // проверку "if (loading)" внутри measurePing
  }, [uri])
  // ------------------------------------------------

  const extractHostAndPort = (uri: string): { host: string; port: number } | null => {
    try {
      // Парсим URI формата vless://uuid@host:port?params
      const match = uri.match(/@([^:]+):(\d+)/)
      if (match) {
        return {
          host: match[1],
          port: parseInt(match[2]),
        }
      }
      return null
    } catch (err) {
      return null
    }
  }

  const measurePing = useCallback(async () => {
    if (!uri) return

    const hostAndPort = extractHostAndPort(uri)
    if (!hostAndPort) {
      setError("Invalid URI format")
      return
    }

    // Пропускаем измерение если предыдущее еще выполняется
    if (loading) {
      return
    }

    try {
      setLoading(true)
      // setError(null) // Убрал отсюда, так как сбрасываем в useEffect при смене URI

      const pingTime = await pingServerEndpoint(hostAndPort.host, hostAndPort.port)

      if (isMountedRef.current) {
        // Фильтруем нереалистичные значения (меньше 1ms)
        const realisticPing = pingTime && pingTime < 1 ? null : pingTime
        setPing(realisticPing)
        setRetryCount(0) // Сбрасываем счетчик попыток при успехе
        lastPingTimeRef.current = Date.now()
      }
    } catch (err) {
      if (isMountedRef.current) {
        const errorMessage = err instanceof Error ? err.message : "Ping failed"
        setError(errorMessage)

        // Увеличиваем счетчик попыток
        setRetryCount(prev => prev + 1)
      }
    } finally {
      if (isMountedRef.current) {
        setLoading(false)
      }
    }
  }, [uri, loading])

  useEffect(() => {
    isMountedRef.current = true

    const startPingInterval = () => {
      // Запускаем немедленно только если URI изменился или это первый запуск
      // (lastPingTimeRef сбрасывается в 0 в верхнем useEffect при смене URI)
      const timeSinceLastPing = Date.now() - lastPingTimeRef.current
      if (timeSinceLastPing > refreshInterval || lastPingTimeRef.current === 0) {
        measurePing()
      }

      // Настраиваем интервал для обновления только если refreshInterval > 0
      if (refreshInterval > 0) {
        // Интервал с учетом количества неудачных попыток
        const effectiveInterval =
          retryCount > 0
            ? Math.min(refreshInterval * (retryCount + 1), 10000) // Увеличиваем интервал при ошибках
            : refreshInterval

        // Очищаем предыдущий интервал перед установкой нового
        if (intervalRef.current) {
          clearInterval(intervalRef.current)
        }

        intervalRef.current = window.setInterval(measurePing, effectiveInterval)
      }
    }

    startPingInterval()

    // Очистка при размонтировании или изменении зависимостей
    return () => {
      // isMountedRef.current = false // Убираем отсюда, так как этот cleanup может сработать при смене retryCount, но компонент жив
      if (intervalRef.current) {
        clearInterval(intervalRef.current)
        intervalRef.current = null
      }
    }
  }, [uri, refreshInterval, retryCount, measurePing])

  // Отдельный эффект для unmount
  useEffect(() => {
    return () => {
      isMountedRef.current = false
    }
  }, [])

  return {
    ping,
    loading,
    error,
  }
}
