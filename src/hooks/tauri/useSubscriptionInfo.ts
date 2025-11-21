// C:\Projects\current\Vishera\src\hooks\tauri\useSubscriptionInfo.ts

import { useEffect, useMemo, useCallback } from "react"
import { useAuth, calculateDaysLeftFromDate } from "./useAuth"
import {
  authenticateUser,
  UserSession,
  disconnect,
  logoutUser,
} from "../../config/tauri.commands.config"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import {
  setSubscriptionData,
  setSubscriptionLoading,
  resetSubscription,
} from "../../store/slices/subscription.slice"
import { logoutSuccess, authSuccess } from "../../store/slices/auth.slice"

interface UseSubscriptionInfoReturn {
  subscriptionInfo: {
    status: string
    startDate: string
    date: string
    daysLeft: number
  } | null
  loading: boolean
  error: string | null
  isExpired: boolean
  refetch: () => void
}

export const useSubscriptionInfo = (): UseSubscriptionInfoReturn => {
  const dispatch = useAppDispatch()
  const { isAuthenticated } = useAuth()
  const { user } = useAppSelector(state => state.auth)

  const { data, loading, error } = useAppSelector(state => state.subscription)

  // Вспомогательная функция полного выхода
  const performLogout = useCallback(async () => {
    console.warn("⛔ [useSubscriptionInfo] Expiration detected. Logging out...")
    try {
      await disconnect()
    } catch (e) {}
    try {
      await logoutUser()
    } catch (e) {}
    dispatch(logoutSuccess())
    dispatch(resetSubscription())
  }, [dispatch])

  const refreshSubscriptionData = useCallback(async () => {
    if (!isAuthenticated || !user?.user_key) return

    try {
      // Попытка обновить сессию.
      // Если подписка истекла, authenticateUser выбросит ошибку "Subscription expired".
      const freshSession: UserSession = await authenticateUser(user.user_key)

      // Если промис выполнился, значит бекенд считает сессию валидной (или еще не понял, что она истекла).
      // Перепроверяем математикой дат на клиенте (на случай 0 дней).
      const calculatedDays = calculateDaysLeftFromDate(freshSession.subscription_day_left)

      if (calculatedDays < 0) {
        await performLogout()
        return
      }

      const statusText = "Active"

      // Обновляем данные UI
      dispatch(
        setSubscriptionData({
          status: statusText,
          startDate: freshSession.subscription_date || "",
          date: freshSession.subscription_day_left || "",
          daysLeft: calculatedDays,
        })
      )

      // Обновляем сессию в хранилище
      dispatch(authSuccess(freshSession))
    } catch (err) {
      // Ошибка может быть "Network error" или "Subscription expired"
      if (isAuthenticated) {
        const errorMsg = err instanceof Error ? err.message : String(err)

        // КЛЮЧЕВОЕ ИСПРАВЛЕНИЕ:
        // Проверяем текст ошибки. Если бекенд вернул ошибку подписки - разлогиниваемся.
        if (errorMsg.includes("Subscription expired")) {
          await performLogout()
        } else {
          console.warn("⚠️ Background sync failed (non-critical):", errorMsg)
        }
      }
    }
  }, [isAuthenticated, user, dispatch, performLogout])

  useEffect(() => {
    if (isAuthenticated && user?.user_key) {
      refreshSubscriptionData()
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const isExpired = useMemo(() => {
    if (data) {
      return data.daysLeft < 0 || data.status === "Expired"
    }
    if (!loading) return true
    return false
  }, [data, loading])

  const effectiveLoading = loading && !data

  return {
    subscriptionInfo: data,
    loading: effectiveLoading,
    error,
    isExpired,
    refetch: () => {
      dispatch(setSubscriptionLoading(true))
      refreshSubscriptionData()
    },
  }
}
