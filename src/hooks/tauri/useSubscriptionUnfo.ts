// hooks/tauri/useSubscriptionInfo.ts
import { useState, useEffect } from "react"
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

        console.log("📦 Raw subscription data:", data)

        // Преобразуем данные из API в формат, ожидаемый компонентом
        const status = data.is_active ? "Active" : "Expired"

        // Форматируем дату начала подписки (subscription_date) в день.месяц.год
        let formattedDate = "Invalid Date"

        if (data.subscription_date) {
          try {
            // Пробуем разные подходы к парсингу даты
            let date: Date

            // Попытка 1: Прямой парсинг
            date = new Date(data.subscription_date)

            // Если первая попытка не удалась, пробуем добавить время
            if (isNaN(date.getTime())) {
              date = new Date(data.subscription_date + "T00:00:00")
            }

            // Если все еще не удалось, пробуем разобрать вручную
            if (isNaN(date.getTime())) {
              const parts = data.subscription_date.split("-")
              if (parts.length === 3) {
                date = new Date(parseInt(parts[0]), parseInt(parts[1]) - 1, parseInt(parts[2]))
              }
            }

            if (!isNaN(date.getTime())) {
              const day = String(date.getDate()).padStart(2, "0")
              const month = String(date.getMonth() + 1).padStart(2, "0")
              const year = date.getFullYear()
              formattedDate = `${day}.${month}.${year}`
            } else {
              console.warn("⚠️ Could not parse date:", data.subscription_date)
              formattedDate = data.subscription_date // Показываем сырую строку как запасной вариант
            }
          } catch (parseError) {
            console.error("❌ Date parsing error:", parseError)
            formattedDate = data.subscription_date // Показываем сырую строку как запасной вариант
          }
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
          originalDate: data.subscription_date,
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
