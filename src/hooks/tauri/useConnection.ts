// C:\Projects\current\Vishera\src\hooks\useConnectionKey.ts

import { useState, useCallback, useEffect, useRef } from "react"
import { useNavigate } from "react-router-dom"
import useLocalStorageState from "../useLocalStorage"
import { useAuth } from "./useAuth"

interface UseConnectionKeyReturn {
  tempKey: string
  setTempKey: (key: string) => void
  error: string
  setError: (error: string) => void
  isLoggingOut: boolean
  handleLogin: () => Promise<void>
  handleLogout: () => Promise<void>
  handleKeyChange: (key: string) => void
  storedKey: string
  isLoading: boolean
  isAuthenticated: boolean
}

export const useConnectionKey = (): UseConnectionKeyReturn => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false)
  const [isLocalLoading, setIsLocalLoading] = useState(false)

  // Защита от двойного вызова (React Strict Mode + Race conditions)
  const attemptingRef = useRef(false)

  const navigate = useNavigate()
  const { login, logout, user, isAuthenticated } = useAuth()

  // 1. Синхронизация полей
  useEffect(() => {
    if (isLoggingOut || isLocalLoading) return
    if (isAuthenticated && user?.user_key) {
      if (tempKey !== user.user_key) setTempKey(user.user_key)
      if (storedKey !== user.user_key) setStoredKey(user.user_key)
    }
  }, [isAuthenticated, user, storedKey, tempKey, setStoredKey, isLoggingOut, isLocalLoading])

  // 2. ИСПРАВЛЕННЫЙ АВТО-ЛОГИН (The Loop Breaker)
  useEffect(() => {
    const autoLogin = async () => {
      // Если ключа нет или мы уже логинимся - стоп
      if (
        !storedKey ||
        !storedKey.trim() ||
        isAuthenticated ||
        user ||
        isLoggingOut ||
        isLocalLoading
      )
        return

      // Если мы уже пробовали в этом рендере/цикле - стоп
      if (attemptingRef.current) return
      attemptingRef.current = true

      setIsLocalLoading(true)

      try {
        await login(storedKey)
        // Если успех - isAuthenticated изменится и сработает навигация или обновление UI
      } catch (err) {
        // >>> ВОТ ОНО РЕШЕНИЕ ПРОБЛЕМЫ <<<
        // Если авто-логин не прошел (Expired), МЫ ДОЛЖНЫ ЗАБЫТЬ ЭТОТ КЛЮЧ
        console.warn("Auto-login rejected:", err)

        // 1. Удаляем из React State хука useLocalStorage
        setStoredKey("")
        // 2. Агрессивно удаляем из браузера, чтобы при ререндере он исчез
        window.localStorage.removeItem("connectionKey")

        setError(err instanceof Error ? err.message : "Authentication failed")
      } finally {
        setIsLocalLoading(false)
        attemptingRef.current = false
      }
    }

    // Запускаем только если storedKey есть и это строка
    if (storedKey && storedKey.length > 5) {
      autoLogin()
    }
  }, [storedKey, isAuthenticated, user, login, isLoggingOut, isLocalLoading, setStoredKey])

  // 3. РУЧНОЙ ВХОД
  const handleLogin = useCallback(async () => {
    if (!tempKey.trim()) {
      setError("validateKey.emptyString")
      return
    }
    if (tempKey.length !== 16) {
      setError("validateKey.keyMustHave")
      return
    }

    setIsLocalLoading(true)
    setError("")

    try {
      // Логинимся
      await login(tempKey)

      // Сохраняем ТОЛЬКО при успехе
      setStoredKey(tempKey)
      window.localStorage.setItem("connectionKey", JSON.stringify(tempKey)) // force update

      sessionStorage.removeItem("skipLockScreen")

      setTimeout(() => {
        navigate("/")
      }, 0)
    } catch (err) {
      console.error("Manual Login Failed:", err)
      // Ошибка входа
      let msg = "authenticationFailed"
      if (err instanceof Error) msg = err.message
      setError(msg)

      // Если ручной ввод провалился - НЕ сохраняем в storedKey!
    } finally {
      setIsLocalLoading(false)
    }
  }, [tempKey, login, setStoredKey, navigate])

  // 4. ВЫХОД
  const handleLogout = useCallback(async () => {
    try {
      setIsLoggingOut(true)
      attemptingRef.current = false

      window.localStorage.removeItem("connectionKey")
      setStoredKey("")
      setTempKey("")
      setError("")

      sessionStorage.setItem("skipLockScreen", "true")

      await logout()
      navigate("/")
    } catch (err) {
      let msg = "logoutFailed"
      if (typeof err === "string") msg = err
      else if (err instanceof Error) msg = err.message
      setError(msg)
    } finally {
      setTimeout(() => setIsLoggingOut(false), 500)
    }
  }, [logout, setStoredKey, navigate])

  const handleKeyChange = useCallback(
    (key: string) => {
      setTempKey(key)
      if (error) setError("")
    },
    [error]
  )

  return {
    tempKey,
    setTempKey,
    error,
    setError,
    isLoggingOut,
    handleLogin,
    handleLogout,
    handleKeyChange,
    storedKey,
    isLoading: isLocalLoading,
    isAuthenticated,
  }
}
