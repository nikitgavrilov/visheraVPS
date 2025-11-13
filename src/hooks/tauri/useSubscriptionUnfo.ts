// hooks/tauri/useSubscriptionInfo.ts
import { useState, useEffect, useMemo } from "react"
import { useAuth } from "./useAuth"
import {
  getSubscriptionInfo,
  SubscriptionInfo as ApiSubscriptionInfo,
} from "../../config/tauri.commands.config"

export interface SubscriptionInfo {
  status: string
  date: string
  daysLeft: number
}

export const useSubscriptionInfo = () => {
  const [subscriptionInfo, setSubscriptionInfo] = useState<SubscriptionInfo | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const { isAuthenticated } = useAuth()

  useEffect(() => {
    const fetchSubscriptionInfo = async () => {
      if (!isAuthenticated) {
        setSubscriptionInfo(null)
        setLoading(false)
        return
      }

      try {
        console.log("🔄 Fetching subscription info from backend...")
        const data: ApiSubscriptionInfo = await getSubscriptionInfo()

        console.log("📦 Raw subscription data from backend:", data)

        // Преобразуем данные из API в формат, ожидаемый компонентом
        const status = data.is_active ? "Active" : "Expired"

        let formattedDate = "Unknown Date"

        // Используем subscription_start из данных бекенда
        if (data.subscription_start) {
          console.log("✅ Using subscription_start from backend")

          // Парсим дату в формате '2025-11-13'
          const date = new Date(data.subscription_start + "T00:00:00")
          if (!isNaN(date.getTime())) {
            const day = String(date.getDate()).padStart(2, "0")
            const month = String(date.getMonth() + 1).padStart(2, "0")
            const year = date.getFullYear()
            formattedDate = `${day}.${month}.${year}`
          } else {
            console.warn("⚠️ Could not parse subscription_start date:", data.subscription_start)
            formattedDate = data.subscription_start // Показываем сырую строку как запасной вариант
          }
        } else {
          console.warn("⚠️ subscription_start is undefined")
          formattedDate = "Unknown Date"
        }

        setSubscriptionInfo({
          status,
          date: formattedDate,
          daysLeft: data.days_remaining,
        })

        console.log("✅ Subscription info processed:", {
          status,
          date: formattedDate,
          daysLeft: data.days_remaining,
          originalDate: data.subscription_start,
        })
      } catch (err) {
        const errorMessage =
          err instanceof Error ? err.message : "Failed to fetch subscription info"
        console.error("❌ Error fetching subscription info:", errorMessage)
        setError(errorMessage)
        setSubscriptionInfo(null)
      } finally {
        setLoading(false)
      }
    }

    fetchSubscriptionInfo()
  }, [isAuthenticated])

  return {
    subscriptionInfo,
    loading,
    error,
    refetch: () => window.location.reload(),
  }
}
