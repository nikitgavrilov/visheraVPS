// C:\Projects\current\Vishera\src\components\parts\lock-screen\EnterKey\EnterKey.tsx

import React, { useState, useCallback } from "react"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import { validateConnectionKey } from "../../../../utils/validateConnectionKey"
import { useLocalStorageState } from "../../../../hooks/useLocalStorage"
import CustomInput from "../../../UI/CustomInput/CustomInput"
import PowerIcon from "../../../../icons/general/PowerIcon"
import styles from "./EnterKey.module.scss"

const EnterKey: React.FC = () => {
  const [key, setKey] = useState("")
  const [error, setError] = useState("")
  const [isLoading, setIsLoading] = useState(false)

  const navigate = useNavigate()
  const { t } = useTranslation()
  const { login } = useAuth()

  const [, setStoredKey] = useLocalStorageState<string>("connectionKey", "")

  const handleLogin = useCallback(async () => {
    if (isLoading) return

    const validation = validateConnectionKey(key, t)
    if (!validation.isValid) {
      setError(validation.error)
      return
    }

    setIsLoading(true)
    setError("")

    try {
      await login(key)
      setStoredKey(key)
      navigate("/")
    } catch (err) {
      // ИСПРАВЛЕНИЕ: Ловим строковые ошибки от Rust ("Subscription expired")
      let errorMsg = "Authentication failed"
      if (typeof err === "string") {
        errorMsg = err
      } else if (err instanceof Error) {
        errorMsg = err.message
      }
      setError(errorMsg)
    } finally {
      setIsLoading(false)
    }
  }, [key, login, navigate, setStoredKey, t, isLoading])

  const handleChange = (value: string) => {
    const newValue = value.slice(0, 16)
    setKey(newValue)
    if (error) setError("")
  }

  const handleSkip = () => {
    sessionStorage.setItem("skipLockScreen", "true")
    navigate("/")
  }

  return (
    <div className={styles.container}>
      <div className={styles.logo}>
        <PowerIcon />
      </div>

      <p className={styles.label}>{t("enterKey")}</p>

      <form
        className={styles.inputWrapper}
        onSubmit={e => {
          e.preventDefault()
          handleLogin()
        }}
      >
        <CustomInput
          type="text"
          placeholder="Key"
          value={key}
          onChange={e => handleChange(e.target.value)}
          disabled={isLoading}
          maxLength={16}
          error={error}
        />
      </form>

      <button
        className={styles.skipButton}
        onClick={handleSkip}
      >
        {t("skip")}
      </button>
    </div>
  )
}

export default EnterKey
