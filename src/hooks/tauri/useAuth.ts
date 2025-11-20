// C:\Projects\current\Vishera\src\hooks\tauri\useAuth.ts

import { useCallback, useEffect, useRef } from "react"
import { authenticateUser, getUserSession, logoutUser } from "./../../config/tauri.commands.config"
import { useAppDispatch, useAppSelector } from "../../store/hooks"
import { authStart, authSuccess, authFailure, logoutSuccess } from "../../store/slices/auth.slice"
import { resetSubscription } from "../../store/slices/subscription.slice"

// Вспомогательная функция для проверки даты
const checkIsExpired = (dateStr: string): boolean => {
  if (!dateStr) return true

  // Создаем дату окончания (ставим конец дня или начало следующего, зависит от логики)
  // Обычно если valid_until 2023-01-01, то 2023-01-01 еще работает, а 2023-01-02 уже нет.
  // Но по вашему описанию, наступление даты = конец.

  const expiryDate = new Date(dateStr)
  const now = new Date()

  // Сбрасываем время в 00:00:00 для корректного сравнения дат
  now.setHours(0, 0, 0, 0)
  expiryDate.setHours(0, 0, 0, 0)

  // Если дата окончания меньше текущей (вчера) или равна текущей (сегодня),
  // и логика "сегодня уже нельзя" -> возвращаем true.
  // Если логика "сегодня включительно", то используйте expiryDate < now.

  // Судя по вашим тестам (19.11 expired если сегодня 19.11):
  return expiryDate.getTime() <= now.getTime()
}

export const useAuth = () => {
  const dispatch = useAppDispatch()
  const { user, isAuthenticated, loading, error, initialized } = useAppSelector(state => state.auth)

  const initCalled = useRef(false)

  const initSession = useCallback(async () => {
    if (!initialized) {
      dispatch(authStart())
    }

    try {
      const storedKeyJson = localStorage.getItem("connectionKey")

      if (storedKeyJson) {
        const storedKey = JSON.parse(storedKeyJson)
        if (storedKey && typeof storedKey === "string" && storedKey.trim()) {
          const session = await authenticateUser(storedKey)

          // Проверка на истечение при авто-логине
          // Если истекла - считаем это ошибкой авторизации, пользователь попадет на LockScreen
          if (checkIsExpired(session.subscription_valid_until)) {
            throw new Error("Subscription expired")
          }

          dispatch(authSuccess(session))
          return
        }
      }

      const session = await getUserSession()
      if (session) {
        // Проверяем сессию и тут на всякий случай
        if (checkIsExpired(session.subscription_valid_until)) {
          throw new Error("Subscription expired")
        }
        dispatch(authSuccess(session))
      } else {
        dispatch(authFailure("No active session"))
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : "Session restoration failed"
      dispatch(authFailure(msg))
    }
  }, [dispatch, initialized])

  useEffect(() => {
    if (!initCalled.current) {
      initCalled.current = true
      initSession()
    }
  }, [initSession])

  const login = useCallback(
    async (userKey: string) => {
      try {
        dispatch(authStart())
        const session = await authenticateUser(userKey)

        // --- РУЧНАЯ ПРОВЕРКА ПОДПИСКИ ---
        if (checkIsExpired(session.subscription_valid_until)) {
          // Выбрасываем ошибку, чтобы код попал в catch блок,
          // dispatch(authSuccess) не сработал,
          // и компонент отрисовал ошибку в инпуте.
          throw new Error("Subscription expired")
        }
        // --------------------------------

        // Сбрасываем статус подписки для UI
        dispatch(resetSubscription())
        dispatch(authSuccess(session))
        return session
      } catch (err) {
        // Если это наша ошибка "Subscription expired", она придет сюда
        const errorMsg = err instanceof Error ? err.message : "Authentication failed"
        dispatch(authFailure(errorMsg))
        throw err // Пробрасываем ошибку дальше в компонент EnterKey
      }
    },
    [dispatch]
  )

  const logout = useCallback(async () => {
    try {
      await logoutUser()
      dispatch(logoutSuccess())
      dispatch(resetSubscription())
    } catch (err) {
      console.error("Logout failed:", err)
      dispatch(logoutSuccess())
      dispatch(resetSubscription())
    }
  }, [dispatch])

  const validate = useCallback(async () => {
    try {
      const session = await getUserSession()
      if (session) {
        dispatch(authSuccess(session))
      }
      return session
    } catch (err) {
      dispatch(logoutSuccess())
      throw err
    }
  }, [dispatch])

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
