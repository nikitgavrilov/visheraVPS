// hooks/tauri/useSubscriptionInfo.ts (альтернативная версия)
import { useState, useEffect } from "react"
import { useAuth } from "./useAuth"

export interface SubscriptionInfo {
  status: string
  date: string
  daysLeft: number
}

export const useSubscriptionInfo = () => {
  const [subscriptionInfo, setSubscriptionInfo] = useState<SubscriptionInfo | null>(null)
  const [loading, setLoading] = useState(true)
  const { user, isAuthenticated } = useAuth()

  useEffect(() => {
    const calculateSubscriptionInfo = () => {
      if (!isAuthenticated || !user) {
        setSubscriptionInfo(null)
        setLoading(false)
        return
      }

      try {
        console.log("🔄 Calculating subscription info from user session...")

        // Парсим дату окончания подписки
        const subscriptionDate = new Date(user.subscription_valid_until)
        const today = new Date()

        // Вычисляем разницу в днях
        const diffTime = subscriptionDate.getTime() - today.getTime()
        const daysLeft = Math.ceil(diffTime / (1000 * 60 * 60 * 24))

        // Определяем статус
        const status = daysLeft > 0 ? "Active" : "Expired"

        // Форматируем дату
        const formattedDate = subscriptionDate.toLocaleDateString("en-US", {
          month: "2-digit",
          day: "2-digit",
          year: "2-digit",
        })

        setSubscriptionInfo({
          status,
          date: formattedDate,
          daysLeft: Math.max(0, daysLeft), // Не показываем отрицательные значения
        })

        console.log("✅ Subscription info calculated:", {
          status,
          date: formattedDate,
          daysLeft: Math.max(0, daysLeft),
        })
      } catch (err) {
        console.error("❌ Error calculating subscription info:", err)
        setSubscriptionInfo(null)
      } finally {
        setLoading(false)
      }
    }

    calculateSubscriptionInfo()
  }, [isAuthenticated, user])

  return {
    subscriptionInfo,
    loading,
    error: null,
    refetch: () => window.location.reload(), // Простая перезагрузка
  }
}
