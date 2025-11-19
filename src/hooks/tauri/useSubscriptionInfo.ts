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
  setSubscriptionLoading,
  setSubscriptionError,
} from "../../store/slices/subscription.slice"

// Типы продублированы для удобства, но лучше импортировать из слайса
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

  // Берем данные из Redux
  const { data, loading, error } = useAppSelector(state => state.subscription)

  const fetchSubscriptionInfo = async () => {
    if (!isAuthenticated) {
      // Если не авторизован, данные можно не чистить, но ошибку не ставим
      return
    }

    try {
      // Если данных нет, показываем лоадер. Если есть - обновляем тихо.
      if (!data) {
        dispatch(setSubscriptionLoading(true))
      }

      const apiData: ApiSubscriptionInfo = await getSubscriptionInfo()

      // Обработка данных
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

      // Определяем статус "Expired" для отображения текста
      // Сама логика блокировки будет ниже через isExpired
      let isSubExpired = !apiData.is_active || apiData.days_remaining <= 0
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
    // Запрашиваем данные при каждом монтировании (или смене авторизации)
    // Но благодаря проверке if (!data) внутри fetch, мигания не будет
    fetchSubscriptionInfo()
  }, [isAuthenticated])

  // Вычисляем isExpired на лету на основе данных из Redux
  const isExpired = useMemo(() => {
    if (!data) return true // Нет данных = считаем истекшей (безопасность)
    if (data.status === "Expired") return true
    if (data.daysLeft <= 0) return true
    return false
  }, [data])

  // Важный момент для UI:
  // Если данные есть в Redux, мы говорим компоненту, что загрузки НЕТ,
  // даже если Redux state.loading === true (фоновое обновление).
  // Это предотвращает мигание скелетонов.
  const effectiveLoading = !data && loading

  return {
    subscriptionInfo: data,
    loading: effectiveLoading,
    error,
    isExpired,
    refetch: fetchSubscriptionInfo,
  }
}
