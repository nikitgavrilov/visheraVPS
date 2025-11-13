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
  const { t } = useTranslation() // Получаем функцию перевода

  const { login, logout, user, loading: authLoading } = useAuth()
  const { disconnect } = useConnection()
  const { status } = useAppStatus()

  // Автоматический логин при наличии сохраненного ключа
  useEffect(() => {
    const autoLogin = async () => {
      if (storedKey && storedKey.trim() && !user) {
        try {
          // Для авто-логина не используем переводы
          const validation = validateConnectionKey(storedKey)
          if (!validation.isValid) {
            setStoredKey("")
            setTempKey("")
            return
          }
          await login(storedKey)
        } catch (err) {
          setStoredKey("")
          setTempKey("")
        }
      }
    }

    autoLogin()
  }, [storedKey, user, login, setStoredKey])

  const handleDone = useCallback(async () => {
    // Валидация ключа с использованием функции перевода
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

      // Если есть активное подключение, сначала отключаемся
      if (status?.connected) {
        console.log("🔌 Disconnecting before logout...")
        await disconnect()
      }

      await logout()
      setStoredKey("")
      setTempKey("")
      setError("")
      setValidationError("")
      console.log("✅ Logout completed successfully")
    } catch (err) {
      console.error("❌ Logout failed:", err)
      setError(err instanceof Error ? err.message : "Logout failed")
    } finally {
      setIsLoggingOut(false)
    }
  }, [logout, disconnect, status, setStoredKey])

  const handleChange = useCallback(
    (item: string) => {
      // Ограничиваем ввод 16 символами
      const newValue = item.slice(0, 16)
      setTempKey(newValue)

      // Очищаем ошибки при изменении
      if (error) setError("")
      if (validationError) setValidationError("")

      // Валидация в реальном времени (опционально)
      if (newValue.length === 16) {
        const validation = validateConnectionKey(newValue, t)
        if (!validation.isValid) {
          setValidationError(validation.error)
        }
      }
    },
    [error, validationError, t]
  )

  // Определяем, нужно ли показывать кнопку logout
  const shouldShowLogout = user && storedKey && storedKey.trim()

  // Объединяем ошибки: сначала показываем ошибки валидации, потом ошибки аутентификации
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

      {/* Кнопка выхода - показываем только когда пользователь аутентифицирован И есть сохраненный ключ */}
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
