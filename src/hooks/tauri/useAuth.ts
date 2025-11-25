// C:\Projects\current\Vishera\src\hooks\tauri\useAuth.ts

import { useCallback, useEffect, useRef } from "react"
import {
  authenticateUser,
  getUserSession,
  logoutUser,
  UserSession,
} from "../../config/tauri.commands.config"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import { authStart, authSuccess, authFailure, logoutSuccess } from "../../store/slices/auth.slice"
import { resetSubscription, setSubscriptionData } from "../../store/slices/subscription.slice"

/**
 * Рассчитывает количество дней, сравнивая ДАТЫ (без учета времени).
 */
export const calculateDaysLeftFromDate = (dateString: string): number => {
  if (!dateString) return 0
  try {
    const parts = dateString.split(/[-./]/)
    let expiryYear, expiryMonth, expiryDay
    if (parts.length === 3) {
      expiryYear = parseInt(parts[0], 10)
      expiryMonth = parseInt(parts[1], 10) - 1
      expiryDay = parseInt(parts[2], 10)
    } else {
      const d = new Date(dateString)
      expiryYear = d.getFullYear()
      expiryMonth = d.getMonth()
      expiryDay = d.getDate()
    }
    const expiryMidnight = new Date(expiryYear, expiryMonth, expiryDay, 0, 0, 0, 0)
    const now = new Date()
    const todayMidnight = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 0, 0, 0, 0)
    const diffTime = expiryMidnight.getTime() - todayMidnight.getTime()
    return Math.round(diffTime / (1000 * 60 * 60 * 24))
  } catch (e) {
    return 0
  }
}

export const useAuth = () => {
  const dispatch = useAppDispatch()
  const { user, isAuthenticated, loading, error, initialized } = useAppSelector(state => state.auth)
  const initCalled = useRef(false)

  const handleSessionSuccess = useCallback(
    (session: UserSession) => {
      const days = calculateDaysLeftFromDate(session.subscription_day_left)

      // ИСПРАВЛЕНИЕ: Теперь блокируем, если days <= 0 (0 дней тоже считается истекшим)
      if (days <= 0) {
        throw new Error("Subscription expired")
      }

      dispatch(
        setSubscriptionData({
          status: "Active",
          startDate: session.subscription_date,
          date: session.subscription_day_left,
          daysLeft: days,
        })
      )

      dispatch(authSuccess(session))
    },
    [dispatch]
  )

  const initSession = useCallback(async () => {
    if (initCalled.current || initialized) return
    initCalled.current = true

    dispatch(authStart())

    try {
      // 1. Попытка восстановить из файла локальной сессии
      const session = await getUserSession()

      if (session) {
        // Оптимистичный UI
        try {
          handleSessionSuccess(session)
        } catch (e) {
          // Если даже по локальному файлу видно, что срок истек - сбрасываем
          console.warn("Local session expired check failed:", e)
          // Принудительно очищаем
          throw e
        }

        // Фоновая проверка валидности ключа через БД (Real check)
        authenticateUser(session.user_key)
          .then(freshSession => {
            // Если всё ок — обновляем данные
            handleSessionSuccess(freshSession)
          })
          .catch(async dbError => {
            console.error("❌ Background DB Validation failed:", dbError)

            // Очистка сессии, если на сервере ошибка (удален или просрочен)
            try {
              await logoutUser()
            } catch (e) {}
            dispatch(logoutSuccess())
            dispatch(resetSubscription())
            dispatch(authFailure("Session invalidated"))
            sessionStorage.removeItem("skipLockScreen")

            // ГЛАВНОЕ: Удаляем ключ из браузера, чтобы при редиректе на LockScreen не было петли
            localStorage.removeItem("connectionKey")
          })
        return
      }

      // 2. Если файла нет, пробуем восстановить из localStorage
      const storedKeyJson = localStorage.getItem("connectionKey")
      let storedKey = ""
      try {
        if (storedKeyJson) storedKey = JSON.parse(storedKeyJson)
      } catch (e) {
        if (storedKeyJson) storedKey = storedKeyJson
      }

      if (storedKey && typeof storedKey === "string" && storedKey.trim()) {
        const newSession = await authenticateUser(storedKey)
        handleSessionSuccess(newSession)
      } else {
        dispatch(authFailure("No active session"))
      }
    } catch (err) {
      const msg =
        typeof err === "string"
          ? err
          : err instanceof Error
          ? err.message
          : "Session restoration failed"

      // Если при инициализации произошла ошибка (Expired), чистим localStorage
      localStorage.removeItem("connectionKey")

      dispatch(authFailure(msg))
    }
  }, [dispatch, initialized, handleSessionSuccess])

  useEffect(() => {
    initSession()
  }, [initSession])

  const login = useCallback(
    async (userKey: string) => {
      try {
        const session = await authenticateUser(userKey)
        dispatch(resetSubscription())
        handleSessionSuccess(session)
        return session
      } catch (err) {
        let errorMsg = "Authentication failed"
        if (typeof err === "string") {
          errorMsg = err
        } else if (err instanceof Error) {
          errorMsg = err.message
        }

        dispatch(authFailure(errorMsg))
        throw err
      }
    },
    [dispatch, handleSessionSuccess]
  )

  const logout = useCallback(async () => {
    try {
      await logoutUser()
    } finally {
      dispatch(logoutSuccess())
      dispatch(resetSubscription())
    }
  }, [dispatch])

  const validate = useCallback(async () => {
    const session = await getUserSession()
    if (session) handleSessionSuccess(session)
    return session
  }, [dispatch, handleSessionSuccess])

  return {
    user,
    loading,
    error,
    isAuthenticated,
    initialized,
    login,
    logout,
    validate,
    clearError: () => {},
  }
}
