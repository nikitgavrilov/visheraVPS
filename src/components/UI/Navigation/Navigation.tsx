// Navigation.tsx
import React from "react"
import styles from "./Navigation.module.scss"
import Arrow from "../../../icons/arrows/Arrow"
import DoneArrow from "../../../icons/arrows/DoneArrow"
import { useNavigate } from "react-router-dom"
import { useTranslation } from "react-i18next"
import LoadingSpinner from "../LoadingSpinner/LoadingSpinner"

interface NavigationProps {
  title: string
  onDone: () => void
  disabled?: boolean
}

const Navigation: React.FC<NavigationProps> = ({ title, onDone, disabled = false }) => {
  const navigate = useNavigate()

  const goBack = () => {
    navigate(-1)
  }

  const handleDoneClick = () => {
    if (!disabled) {
      onDone()
    }
  }

  const { t } = useTranslation()

  return (
    <nav className={styles.nav}>
      <div
        className={styles.back}
        onClick={goBack}
      >
        <div className={styles.arrow}>
          <Arrow />
        </div>
        <p>{t("back")}</p>
      </div>
      <h2 className={styles.title}>{title}</h2>
      <div
        className={`${styles.done} ${disabled ? styles.disabled : ""}`}
        onClick={handleDoneClick}
      >
        {disabled ? (
          <LoadingSpinner
            width={20}
            height={20}
          />
        ) : (
          <DoneArrow />
        )}
      </div>
    </nav>
  )
}

export default Navigation
