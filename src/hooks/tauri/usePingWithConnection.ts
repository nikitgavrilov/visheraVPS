// hooks/tauri/usePingWithConnection.ts
import { usePing } from "./usePing"
import { useAppStatus } from "./useAppStatus"
import { useEffect, useRef } from "react"

export const usePingWithConnection = (uri: string, refreshInterval: number = 3000) => {
  const { status } = useAppStatus()
  const isConnected = status?.connected || false
  const wasConnectedRef = useRef(false)

  // Всегда передаем URI, но управляем интервалом обновления
  const { ping, loading, error } = usePing(
    uri,
    isConnected ? 0 : refreshInterval // Отключаем интервал когда подключение активно
  )

  // Эффект для возобновления пинга при отключении
  useEffect(() => {
    if (wasConnectedRef.current && !isConnected) {
      // Только что отключились - ничего не делаем, usePing сам возобновит интервал
    }
    wasConnectedRef.current = isConnected
  }, [isConnected])

  return {
    ping: isConnected ? null : ping, // При подключении возвращаем null чтобы скрыть пинг
    loading: isConnected ? false : loading, // Не показываем загрузку при активном подключении
    error: isConnected ? null : error, // Не показываем ошибки при активном подключении
  }
}
