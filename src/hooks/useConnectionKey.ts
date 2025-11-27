// C:\Projects\current\Vishera\src\hooks\useConnectionKey.ts

import { useState, useCallback, useEffect, useRef } from "react"
import { useNavigate, useLocation } from "react-router-dom" // <--- 1. Добавили useLocation
import { useAuth } from "./tauri/useAuth"
import { useLocalStorageState } from "./useLocalStorage"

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

  // ИСПРАВЛЕНИЕ: Ref для предотвращения бесконечного цикла авто-логина
  const attemptedAutoLoginRef = useRef<string | null>(null)

  const navigate = useNavigate()
  const location = useLocation() // <--- 2. Инициализируем хук
  const { login, logout, user, isAuthenticated } = useAuth()

  // 1. Синхронизация полей (если уже залогинены)
  useEffect(() => {
    if (isLoggingOut || isLocalLoading) return
    if (isAuthenticated && user?.user_key) {
      if (tempKey !== user.user_key) setTempKey(user.user_key)
      if (storedKey !== user.user_key) setStoredKey(user.user_key)
    }
  }, [isAuthenticated, user, storedKey, tempKey, setStoredKey, isLoggingOut, isLocalLoading])

  // 2. ИСПРАВЛЕННЫЙ АВТО-ЛОГИН (Анти-спам и анти-мигание)
  useEffect(() => {
    const autoLogin = async () => {
      // Условия запуска: ключ есть, мы не авторизованы, не в процессе выхода/входа
      if (
        !storedKey ||
        !storedKey.trim() ||
        isAuthenticated ||
        user ||
        isLoggingOut ||
        isLocalLoading
      )
        return

      // ГЛАВНОЕ: Если мы уже пытались войти с этим ключом и упали с ошибкой - СТОП.
      // Это предотвращает петлю (запрос -> ошибка -> ререндер -> запрос...)
      if (attemptedAutoLoginRef.current === storedKey) return

      // Запоминаем, что мы начали попытку с этим ключом
      attemptedAutoLoginRef.current = storedKey

      setIsLocalLoading(true)

      try {
        await login(storedKey)
        // Если успешно, isAuthenticated станет true, и этот эффект больше не сработает
      } catch (err) {
        // ОШИБКА АВТО-ЛОГИНА (Например "Subscription expired")
        console.warn("Auto-login rejected:", err)

        // 1. Чистим поле ввода, чтобы юзер видел ошибку, но старый ключ не мозолил глаза
        setTempKey("")

        // 2. Агрессивно чистим LocalStorage, чтобы при F5 не было повтора
        setStoredKey("")
        window.localStorage.removeItem("connectionKey")

        // 3. Выводим ошибку, интерфейс разблокируется
        setError(err instanceof Error ? err.message : "Authentication failed")
      } finally {
        setIsLocalLoading(false)
      }
    }

    // Запускаем только если ключ длиннее 5 символов (базовая защита от мусора)
    if (storedKey && storedKey.length > 5) {
      autoLogin()
    }
  }, [storedKey, isAuthenticated, user, login, isLoggingOut, isLocalLoading, setStoredKey])

  // 3. РУЧНОЙ ВХОД
  const handleLogin = useCallback(async () => {
    const cleanKey = tempKey.trim()

    // Валидация
    if (!cleanKey) {
      setError("validateKey.emptyString")
      return
    }
    if (cleanKey.length !== 16) {
      setError("validateKey.keyMustHave")
      return
    }

    setIsLocalLoading(true)
    setError("")

    try {
      // 1. Пробуем войти
      await login(cleanKey)

      // 2. Если УСПЕШНО - только тогда сохраняем ключ
      setStoredKey(cleanKey)
      window.localStorage.setItem("connectionKey", JSON.stringify(cleanKey))

      // Сбрасываем блокировку автологина (т.к. ключ теперь валидный)
      attemptedAutoLoginRef.current = cleanKey

      sessionStorage.removeItem("skipLockScreen")

      // <--- 3. УСЛОВНАЯ НАВИГАЦИЯ ---
      // Если мы находимся на экране блокировки - идем на главную.
      // Если на странице ввода ключа (в настройках) - остаемся на месте.
      if (location.pathname === "/lock-screen") {
        navigate("/")
      }
    } catch (err) {
      // 3. ЕСЛИ ОШИБКА (Expired)
      console.error("Manual Login Failed:", err)

      let msg = "authenticationFailed"
      if (err instanceof Error) msg = err.message

      setError(msg)

      // ВАЖНО: Мы НЕ сохраняем ключ в localStorage.
      // Поэтому при перезагрузке авто-логина не будет.
    } finally {
      setIsLocalLoading(false)
    }
  }, [tempKey, login, setStoredKey, navigate, location.pathname]) // <--- 4. Добавили location.pathname в зависимости

  // 4. ВЫХОД
  const handleLogout = useCallback(async () => {
    try {
      setIsLoggingOut(true)

      // Сбрасываем ref при выходе
      attemptedAutoLoginRef.current = null

      window.localStorage.removeItem("connectionKey")
      setStoredKey("")
      setTempKey("")
      setError("")

      sessionStorage.setItem("skipLockScreen", "true")

      await logout()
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
      // Если юзер начал вводить новый ключ - сбрасываем защиту от повтора
      attemptedAutoLoginRef.current = null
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
