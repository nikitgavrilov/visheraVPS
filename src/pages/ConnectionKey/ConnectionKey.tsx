// ConnectionKey.tsx
import React, { useState, useEffect } from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"
import { useNavigate } from "react-router-dom"
import useLocalStorageState from "../../hooks/useLocalStorage"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../hooks/tauri/useAuth"
import styles from "./ConnectionKey.module.scss"

const ConnectionKey: React.FC = () => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const [isLoggingOut, setIsLoggingOut] = useState(false) // Локальное состояние для выхода
  const navigate = useNavigate()
  const { t } = useTranslation()

  const { login, logout, user, loading: authLoading } = useAuth()

  useEffect(() => {
    const autoLogin = async () => {
      if (storedKey && storedKey.trim() && !user) {
        try {
          await login(storedKey)
        } catch (err) {
          setStoredKey("")
          setTempKey("")
        }
      }
    }

    autoLogin()
  }, [storedKey, user, login, setStoredKey])

  const handleDone = async () => {
    if (!tempKey.trim()) {
      setError("Вы пытаетесь отправить пустую строку")
      return
    }

    try {
      await login(tempKey)
      setStoredKey(tempKey)
      navigate("/")
    } catch (err) {
      setError(err instanceof Error ? err.message : "Authentication failed")
    }
  }

  const handleLogout = async () => {
    try {
      setIsLoggingOut(true) // Устанавливаем состояние "выход выполняется"
      await logout()
      setStoredKey("")
      setTempKey("")
      setError("")
    } catch (err) {
      setError(err instanceof Error ? err.message : "Logout failed")
    } finally {
      setIsLoggingOut(false) // Сбрасываем состояние независимо от результата
    }
  }

  const handleChange = (item: string) => {
    setTempKey(item)
    if (error && item.trim()) {
      setError("")
    }
  }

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
        error={error}
        disabled={authLoading}
      />

      {/* Кнопка выхода */}
      {user && (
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
