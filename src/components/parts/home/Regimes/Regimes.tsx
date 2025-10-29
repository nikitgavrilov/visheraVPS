import React, { useState } from "react"
import styles from "./Regimes.module.scss"

type Regime = "rules" | "global"

const Regimes: React.FC = () => {
  const [currentRegime, setCurrentRegime] = useState<Regime>("global")

  return (
    <div className={styles.regimes}>
      <div className={styles.body}>
        <p
          onClick={() => setCurrentRegime("rules")}
          className={currentRegime === "rules" ? `${styles.rules} ${styles.active}` : styles.rules}
        >
          Rules
        </p>
        <p
          onClick={() => setCurrentRegime("global")}
          className={
            currentRegime === "global" ? `${styles.global} ${styles.active}` : styles.global
          }
        >
          Global
        </p>
      </div>
    </div>
  )
}

export default Regimes
