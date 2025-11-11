import React, { useCallback } from "react"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
import styles from "./Navigation.module.scss"
import Arrow from "../../../icons/arrows/Arrow"
import DoneArrow from "../../../icons/arrows/DoneArrow"
import LoadingSpinner from "../LoadingSpinner/LoadingSpinner"

interface NavigationProps {
  title: string
  onDone: () => void
  disabled?: boolean
}

const Navigation: React.FC<NavigationProps> = ({ title, onDone, disabled = false }) => {
  const navigate = useNavigate()
  const { t } = useTranslation()

  const goBack = useCallback(() => {
    navigate(-1)
  }, [navigate])

  const handleDoneClick = useCallback(() => {
    if (!disabled) {
      onDone()
    }
  }, [disabled, onDone])

  return (
    <nav className={styles.nav}>
      <button
        className={styles.back}
        onClick={goBack}
        type="button"
        aria-label={t("back")}
      >
        <div
          className={styles.arrow}
          aria-hidden="true"
        >
          <Arrow />
        </div>
        <p>{t("back")}</p>
      </button>

      <h1 className={styles.title}>{title}</h1>

      <button
        className={`${styles.done} ${disabled ? styles.disabled : ""}`}
        onClick={handleDoneClick}
        disabled={disabled}
        type="button"
        aria-label={t("done")}
      >
        {disabled ? (
          <LoadingSpinner
            width={20}
            height={20}
          />
        ) : (
          <DoneArrow />
        )}
      </button>
    </nav>
  )
}

export default Navigation
