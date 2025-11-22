// C:\Projects\current\Vishera\src\components\parts\lock-screen\EnterKey\EnterKey.tsx

import React, { useCallback, useState } from "react"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
// Убедитесь, что путь до хука правильный, либо используйте путь до ../../../../hooks/useConnectionKey
import { useConnectionKey } from "../../../../hooks/useConnectionKey"
import { useLocalStorageState } from "../../../../hooks/useLocalStorage"
import CustomInput from "../../../UI/CustomInput/CustomInput"
import PowerIcon from "../../../../icons/general/PowerIcon"
import styles from "./EnterKey.module.scss"

// Маленькая обертка над формой для совместимости, если CustomInput не оборачивает в form сам
const FormWrapper = ({
  children,
  onSubmit,
}: {
  children: React.ReactNode
  onSubmit: () => void
}) => (
  <form
    style={{ width: "100%" }}
    onSubmit={e => {
      e.preventDefault()
      onSubmit()
    }}
  >
    {children}
  </form>
)

const EnterKey: React.FC = () => {
  const navigate = useNavigate()
  const { t } = useTranslation()

  // Используем наш "Умный" хук с логикой логина
  const {
    tempKey,
    handleKeyChange,
    handleLogin, // Эта функция уже делает всю магию (валидация, сохранение, редирект)
    error,
    isLoading,
    setError,
  } = useConnectionKey()

  // Для управления storage пропуска экрана
  const [,] = useLocalStorageState<string>("connectionKey", "")

  const handleSkip = () => {
    sessionStorage.setItem("skipLockScreen", "true")
    navigate("/")
  }

  const onKeyChange = (val: string) => {
    // Очищаем ошибку при вводе
    if (error) setError("")
    handleKeyChange(val)
  }

  return (
    <div className={styles.container}>
      <div className={styles.logo}>
        <PowerIcon />
      </div>

      <p className={styles.label}>{t("enterKey")}</p>

      <div className={styles.inputWrapper}>
        {/* Форма обрабатывает Enter */}
        <FormWrapper onSubmit={handleLogin}>
          <CustomInput
            type="text"
            placeholder="Key"
            value={tempKey}
            onChange={e => onKeyChange(e.target.value)} // CustomInput может возвращать event или value, проверьте ваш компонент
            disabled={isLoading}
            maxLength={16}
            error={error ? t(error) : ""}
          />
        </FormWrapper>
      </div>

      {/* НОВАЯ КНОПКА - Обрабатывает клик */}
      <button
        className={styles.submitButton}
        onClick={handleLogin}
        disabled={isLoading}
      >
        {isLoading ? "..." : t("sendKey")}
      </button>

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
