// C:\Projects\current\Vishera\src\components\parts\home\Regimes\Regimes.tsx

import React, { useRef, useEffect, useState, useCallback } from "react"
import styles from "./Regimes.module.scss"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import { Regime } from "../../../../types/IRegime"

interface RegimesProps {
  currentRegime: Regime
  onRegimeChange: (regime: Regime) => void
  disabled?: boolean
}

const Regimes: React.FC<RegimesProps> = ({ currentRegime, onRegimeChange, disabled = false }) => {
  const { isAuthenticated } = useAuth()
  const { t } = useTranslation()

  const refs = {
    body: useRef<HTMLDivElement>(null),
    customRu: useRef<HTMLParagraphElement>(null),
    global: useRef<HTMLParagraphElement>(null),
  }

  const [bgStyle, setBgStyle] = useState({ left: 0, width: 0, height: 0 })

  const handleRegimeChange = (regime: Regime) => {
    if (!isAuthenticated || disabled) return
    onRegimeChange(regime)
  }

  const updateBackgroundPosition = useCallback(() => {
    if (!isAuthenticated || !refs.body.current) return

    const targetRef = currentRegime === "custom ru" ? refs.customRu : refs.global
    const targetEl = targetRef.current
    const bodyEl = refs.body.current

    if (targetEl && bodyEl) {
      const bodyRect = bodyEl.getBoundingClientRect()
      const targetRect = targetEl.getBoundingClientRect()

      setBgStyle({
        left: targetRect.left - bodyRect.left,
        width: targetRect.width,
        height: targetRect.height,
      })
    }
  }, [currentRegime, isAuthenticated])

  useEffect(() => {
    if (!isAuthenticated) return

    // Небольшая задержка для гарантии рендеринга шрифтов/стилей
    const timer = setTimeout(updateBackgroundPosition, 50)
    window.addEventListener("resize", updateBackgroundPosition)

    return () => {
      clearTimeout(timer)
      window.removeEventListener("resize", updateBackgroundPosition)
    }
  }, [updateBackgroundPosition, isAuthenticated])

  const containerClasses = `
    ${styles.regimes} 
    ${!isAuthenticated ? styles.disabled : ""} 
    ${disabled ? styles.operationDisabled : ""}
  `

  return (
    <div className={containerClasses}>
      <div
        className={styles.body}
        ref={refs.body}
      >
        {isAuthenticated && !disabled && (
          <div
            className={styles.background}
            style={{
              left: `${bgStyle.left}px`,
              width: `${bgStyle.width}px`,
              height: `${bgStyle.height}px`,
            }}
          />
        )}

        <p
          ref={refs.customRu}
          onClick={() => handleRegimeChange("custom ru")}
          className={`${styles.customRu} ${currentRegime === "custom ru" ? styles.active : ""}`}
        >
          {t("regimeCustom")}
        </p>
        <p
          ref={refs.global}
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
