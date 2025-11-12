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

        // Используем дату начала подписки (authenticated_at) вместо даты окончания
        const subscriptionStartDate = new Date(user.authenticated_at)
        const subscriptionEndDate = new Date(user.subscription_valid_until)
        const today = new Date()

        // Вычисляем разницу в днях до окончания подписки
        const diffTime = subscriptionEndDate.getTime() - today.getTime()
        const daysLeft = Math.ceil(diffTime / (1000 * 60 * 60 * 24))

        // Определяем статус
        const status = daysLeft > 0 ? "Active" : "Expired"

        // Форматируем дату начала подписки в формат день.месяц.год
        const day = String(subscriptionStartDate.getDate()).padStart(2, "0")
        const month = String(subscriptionStartDate.getMonth() + 1).padStart(2, "0")
        const year = subscriptionStartDate.getFullYear()
        const formattedDate = `${day}.${month}.${year}`

        setSubscriptionInfo({
          status,
          date: formattedDate,
          daysLeft: Math.max(0, daysLeft), // Не показываем отрицательные значения
        })

        console.log("✅ Subscription info calculated:", {
          status,
          date: formattedDate,
          daysLeft: Math.max(0, daysLeft),
          startDate: user.authenticated_at,
          endDate: user.subscription_valid_until,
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
    refetch: () => window.location.reload(),
  }
}
