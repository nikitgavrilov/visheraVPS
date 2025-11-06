import React, { useState, useRef, useEffect } from "react"
import styles from "./Regimes.module.scss"
import useLocalStorageState from "../../../../hooks/useLocalStorage"
import { useTranslation } from "react-i18next"

type Regime = "rules" | "global"

const Regimes: React.FC = () => {
  const [currentRegime, setCurrentRegime] = useLocalStorageState<Regime>("currentRegime", "global")

  const { t } = useTranslation()

  const bodyRef = useRef<HTMLDivElement>(null)
  const rulesRef = useRef<HTMLParagraphElement>(null)
  const globalRef = useRef<HTMLParagraphElement>(null)
  const [backgroundPosition, setBackgroundPosition] = useState({ left: 0, width: 0, height: 0 })

  const handleRegimeChange = (regime: Regime) => {
    setCurrentRegime(regime)
  }

  useEffect(() => {
    const updateBackgroundPosition = () => {
      if (!bodyRef.current) return

      const bodyRect = bodyRef.current.getBoundingClientRect()
      let targetElement: HTMLElement | null = null

      if (currentRegime === "rules" && rulesRef.current) {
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
    const timer = setTimeout(updateBackgroundPosition, 0)
    window.addEventListener("resize", updateBackgroundPosition)

    return () => {
      clearTimeout(timer)
      window.removeEventListener("resize", updateBackgroundPosition)
    }
  }, [currentRegime])

  return (
    <div className={styles.regimes}>
      <div
        className={styles.body}
        ref={bodyRef}
      >
        <div
          className={styles.background}
          style={{
            left: `${backgroundPosition.left}px`,
            width: `${backgroundPosition.width}px`,
            height: `${backgroundPosition.height}px`,
            transition: "left 0.3s ease, width 0.3s ease, height 0.3s ease",
          }}
        />

        <p
          ref={rulesRef}
          onClick={() => handleRegimeChange("rules")}
          className={styles.rules}
        >
          {t("regimeRules")}
        </p>
        <p
          ref={globalRef}
          onClick={() => handleRegimeChange("global")}
          className={styles.global}
        >
          {t("regimeGlobal")}
        </p>
      </div>
    </div>
  )
}

export default Regimes
