// C:\Projects\current\Vishera\src\hooks\tauri\useSubscriptionUnfo.ts

import { useEffect, useMemo } from "react"
import { useAuth } from "./useAuth"
import {
  getSubscriptionInfo,
  SubscriptionInfo as ApiSubscriptionInfo,
} from "../../config/tauri.commands.config"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import {
  setSubscriptionData,
  setSubscriptionLoading, // Может пригодиться для ручного рефетча
  setSubscriptionError,
} from "../../store/slices/subscription.slice"

interface SubscriptionInfo {
  status: string
  date: string
  daysLeft: number
}

interface UseSubscriptionInfoReturn {
  subscriptionInfo: SubscriptionInfo | null
  loading: boolean
  error: string | null
  isExpired: boolean
  refetch: () => void
}

export const useSubscriptionInfo = (): UseSubscriptionInfoReturn => {
  const dispatch = useAppDispatch()
  const { isAuthenticated } = useAuth()

  const { data, loading, error } = useAppSelector(state => state.subscription)

  const fetchSubscriptionInfo = async () => {
    if (!isAuthenticated) {
      return
    }

    try {
      // Запрос данных
      const apiData: ApiSubscriptionInfo = await getSubscriptionInfo()

      let formattedDate = "Unknown Date"
      if (apiData.subscription_start) {
        const date = new Date(apiData.subscription_start)
        if (!isNaN(date.getTime())) {
          const day = String(date.getDate()).padStart(2, "0")
          const month = String(date.getMonth() + 1).padStart(2, "0")
          const year = date.getFullYear()
          formattedDate = `${day}.${month}.${year}`
        } else {
          formattedDate = apiData.subscription_start
        }
      }

      let isSubExpired = !apiData.is_active || apiData.days_remaining <= 0
      // Если дней 0 - считаем истекшей
      if (apiData.days_remaining === 0) isSubExpired = true

      const statusText = isSubExpired ? "Expired" : "Active"

      dispatch(
        setSubscriptionData({
          status: statusText,
          date: formattedDate,
          daysLeft: apiData.days_remaining,
        })
      )
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "Failed to fetch subscription info"
      dispatch(setSubscriptionError(errorMessage))
    }
  }

  useEffect(() => {
    fetchSubscriptionInfo()
  }, [isAuthenticated])

  // Вычисляем isExpired
  const isExpired = useMemo(() => {
    // Если данных нет - считаем expired, НО только если загрузка завершена.
    // Этот флаг будет использоваться в RoutesApp вместе с проверкой loading.
    if (!data) return true
    if (data.status === "Expired") return true
    if (data.daysLeft <= 0) return true
    return false
  }, [data])

  // Эффективная загрузка:
  // Если данные уже есть (от предыдущей сессии), мы не показываем лоадер (stale-while-revalidate),
  // чтобы не мигало. Если данных нет совсем - показываем реальный статус loading.
  const effectiveLoading = !data && loading

  return {
    subscriptionInfo: data,
    loading: effectiveLoading,
    error,
    isExpired,
    refetch: () => {
      dispatch(setSubscriptionLoading(true))
      fetchSubscriptionInfo()
    },
  }
}
