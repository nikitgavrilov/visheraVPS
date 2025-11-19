// C:\Projects\current\Vishera\src\pages\ConnectionKey\ConnectionKey.tsx

import React, { useState, useEffect, useCallback } from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"
import { useNavigate } from "react-router-dom"
import useLocalStorageState from "../../hooks/useLocalStorage"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../hooks/tauri/useAuth"
import { useConnection } from "../../hooks/tauri/useConnection"
import { useAppStatus } from "../../hooks/tauri/useAppStatus"
import { validateConnectionKey } from "../../utils/validateConnectionKey"
import styles from "./ConnectionKey.module.scss"

const ConnectionKey: React.FC = () => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [validationError, setValidationError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false)

  const navigate = useNavigate()
  const { t } = useTranslation()

  const { login, logout, user, loading: authLoading } = useAuth()
  const { disconnect } = useConnection()
  const { status } = useAppStatus()

  // --- УДАЛЕН useEffect с autoLogin ---
  // Логика авто-логина перенесена в useAuth.ts для глобального действия

  // Если мы зашли на эту страницу и уже авторизованы (сработал глобальный useAuth) - редиректим на Home
  useEffect(() => {
    if (user && !authLoading && storedKey) {
      // Можно добавить проверку "Если мы не хотим явно разлогиниться"
      // Но обычно, если юзер авторизован, ему нечего делать на странице ввода ключа,
      // кроме случая, когда он хочет сменить ключ.
      // Оставим пока без авто-редиректа, чтобы пользователь мог нажать Logout,
      // или раскомментируйте строку ниже, если нужен авто-вход:
      // navigate("/")
    }
  }, [user, authLoading, storedKey, navigate])

  const handleDone = useCallback(async () => {
    const validation = validateConnectionKey(tempKey, t)
    if (!validation.isValid) {
      setValidationError(validation.error)
      return
    }

    try {
      await login(tempKey)
      setStoredKey(tempKey)
      setValidationError("")
      setError("")
      navigate("/")
    } catch (err) {
      setError(err instanceof Error ? err.message : "Authentication failed")
      setValidationError("")
    }
  }, [tempKey, login, setStoredKey, navigate, t])

  const handleLogout = useCallback(async () => {
    try {
      setIsLoggingOut(true)

      if (status?.connected) {
        console.log("🔌 Disconnecting before logout...")
        await disconnect()
      }

      await logout()
      setStoredKey("")
      setTempKey("")
      setError("")
      setValidationError("")
    } catch (err) {
      console.error("❌ Logout failed:", err)
      setError(err instanceof Error ? err.message : "Logout failed")
    } finally {
      setIsLoggingOut(false)
    }
  }, [logout, disconnect, status, setStoredKey])

  const handleChange = useCallback(
    (item: string) => {
      const newValue = item.slice(0, 16)
      setTempKey(newValue)

      if (error) setError("")
      if (validationError) setValidationError("")

      if (newValue.length === 16) {
        const validation = validateConnectionKey(newValue, t)
        if (!validation.isValid) {
          setValidationError(validation.error)
        }
      }
    },
    [error, validationError, t]
  )

  const shouldShowLogout = user && storedKey && storedKey.trim()
  const displayError = validationError || error

  return (
    <main>
      <Navigation
        title={t("connectionKey")}
        onDone={handleDone}
        disabled={authLoading}
      />
      <InputKey
        value={tempKey}
        onChange={handleChange}
        error={displayError}
        disabled={authLoading}
        maxLength={16}
      />

      {shouldShowLogout && (
        <div className={styles.logoutSection}>
          <button
            className={styles.logoutButton}
            onClick={handleLogout}
            disabled={isLoggingOut}
          >
            {isLoggingOut ? t("loggingOut") : t("logout")}
          </button>
        </div>
      )}
    </main>
  )
}

export default ConnectionKey
