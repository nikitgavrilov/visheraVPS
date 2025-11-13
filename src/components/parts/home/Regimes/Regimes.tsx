// Regimes.tsx
import React, { useState, useRef, useEffect, useCallback } from "react"
import styles from "./Regimes.module.scss"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import { Regime } from "../../../../types/IRegime"

interface RegimesProps {
  currentRegime: Regime
  onRegimeChange: (regime: Regime) => void
<<<<<<< HEAD
  disabled?: boolean // Добавлено свойство disabled
=======
  disabled?: boolean // Добавляем пропс disabled
>>>>>>> test-backend
}

const Regimes: React.FC<RegimesProps> = ({ currentRegime, onRegimeChange, disabled = false }) => {
  const { isAuthenticated } = useAuth()
  const { t } = useTranslation()

  const bodyRef = useRef<HTMLDivElement>(null)
  const customRuRef = useRef<HTMLParagraphElement>(null)
  const globalRef = useRef<HTMLParagraphElement>(null)
  const [backgroundPosition, setBackgroundPosition] = useState({ left: 0, width: 0, height: 0 })

  const handleRegimeChange = useCallback(
    (regime: Regime) => {
<<<<<<< HEAD
      if (!isAuthenticated || disabled) {
        console.log(
          "🔒 [Regimes] Component is disabled or not authenticated, ignoring regime change"
        )
        return
      }
      onRegimeChange(regime)
    },
    [isAuthenticated, onRegimeChange, disabled]
=======
      if (!isAuthenticated || disabled) return // Добавляем проверку на disabled
      onRegimeChange(regime)
    },
    [isAuthenticated, onRegimeChange, disabled] // Добавляем disabled в зависимости
>>>>>>> test-backend
  )

  const updateBackgroundPosition = useCallback(() => {
    if (!isAuthenticated || !bodyRef.current) return

    const bodyRect = bodyRef.current.getBoundingClientRect()
    let targetElement: HTMLElement | null = null

    if (currentRegime === "custom ru" && customRuRef.current) {
      targetElement = customRuRef.current
    } else if (currentRegime === "global" && globalRef.current) {
      targetElement = globalRef.current
    }

    if (targetElement) {
      const rect = targetElement.getBoundingClientRect()
      setBackgroundPosition({
        left: rect.left - bodyRect.left,
        width: rect.width,
        height: rect.height,
      })
    }
  }, [currentRegime, isAuthenticated])

  useEffect(() => {
    if (!isAuthenticated) return

    updateBackgroundPosition()
    const timer = setTimeout(updateBackgroundPosition, 100)
    window.addEventListener("resize", updateBackgroundPosition)

    return () => {
      clearTimeout(timer)
      window.removeEventListener("resize", updateBackgroundPosition)
    }
  }, [currentRegime, isAuthenticated, updateBackgroundPosition])

  return (
    <div
      className={`${styles.regimes} ${!isAuthenticated ? styles.disabled : ""} ${
<<<<<<< HEAD
        disabled ? styles.disabled : ""
=======
        disabled ? styles.operationDisabled : ""
>>>>>>> test-backend
      }`}
    >
      <div
        className={styles.body}
        ref={bodyRef}
      >
        {isAuthenticated && !disabled && (
          <div
            className={styles.background}
            style={{
              left: `${backgroundPosition.left}px`,
              width: `${backgroundPosition.width}px`,
              height: `${backgroundPosition.height}px`,
            }}
          />
        )}

        <p
<<<<<<< HEAD
          ref={rulesRef}
          onClick={() => handleRegimeChange("rule")}
          className={`${styles.rules} ${currentRegime === "rule" ? styles.active : ""} ${
            disabled ? styles.disabled : ""
          }`}
=======
          ref={customRuRef}
          onClick={() => handleRegimeChange("custom ru")}
          className={`${styles.customRu} ${currentRegime === "custom ru" ? styles.active : ""}`}
>>>>>>> test-backend
        >
          {t("regimeCustom")}
        </p>
        <p
          ref={globalRef}
          onClick={() => handleRegimeChange("global")}
          className={`${styles.global} ${currentRegime === "global" ? styles.active : ""} ${
            disabled ? styles.disabled : ""
          }`}
        >
          {t("regimeGlobal")}
        </p>
      </div>
    </div>
  )
}

export default Regimes
