// Regimes.tsx
import React, { useState, useRef, useEffect } from "react"
import styles from "./Regimes.module.scss"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import { useCustomRule } from "../../../../hooks/tauri/useCustomRule"
import { Regime } from "../../../../types/IRegime"

interface RegimesProps {
  currentRegime: Regime
  onRegimeChange: (regime: Regime) => void
}

const Regimes: React.FC<RegimesProps> = ({ currentRegime, onRegimeChange }) => {
  const { isAuthenticated } = useAuth()
  const { isCustomModeActive } = useCustomRule()
  const { t } = useTranslation()

  const bodyRef = useRef<HTMLDivElement>(null)
  const rulesRef = useRef<HTMLParagraphElement>(null)
  const globalRef = useRef<HTMLParagraphElement>(null)
  const [backgroundPosition, setBackgroundPosition] = useState({ left: 0, width: 0, height: 0 })

  const handleRegimeChange = (regime: Regime) => {
    if (!isAuthenticated) return
    onRegimeChange(regime)
  }

  useEffect(() => {
    if (!isAuthenticated) return

    const updateBackgroundPosition = () => {
      if (!bodyRef.current) return

      const bodyRect = bodyRef.current.getBoundingClientRect()
      let targetElement: HTMLElement | null = null

      if (currentRegime === "rule" && rulesRef.current) {
        targetElement = rulesRef.current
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
    }

    // Обновляем позицию при изменении режима
    updateBackgroundPosition()

    const timer = setTimeout(updateBackgroundPosition, 100) // Небольшая задержка для гарантии
    window.addEventListener("resize", updateBackgroundPosition)

    return () => {
      clearTimeout(timer)
      window.removeEventListener("resize", updateBackgroundPosition)
    }
  }, [currentRegime, isAuthenticated])

  return (
    <div className={`${styles.regimes} ${!isAuthenticated ? styles.disabled : ""}`}>
      <div
        className={styles.body}
        ref={bodyRef}
      >
        {isAuthenticated && (
          <div
            className={styles.background}
            style={{
              left: `${backgroundPosition.left}px`,
              width: `${backgroundPosition.width}px`,
              height: `${backgroundPosition.height}px`,
              transition: "left 0.3s ease, width 0.3s ease, height 0.3s ease",
            }}
          />
        )}

        <p
          ref={rulesRef}
          onClick={() => handleRegimeChange("rule")}
          className={`${styles.rules} ${currentRegime === "rule" ? styles.active : ""}`}
        >
          {t("regimeRules")}
        </p>
        <p
          ref={globalRef}
          onClick={() => handleRegimeChange("global")}
          className={`${styles.global} ${currentRegime === "global" ? styles.active : ""}`}
        >
          {t("regimeGlobal")}
        </p>
      </div>
    </div>
  )
}

export default Regimes
