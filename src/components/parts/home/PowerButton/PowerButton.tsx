import React, { useState } from "react"
import styles from "./PowerButton.module.scss"
import PowerIcon from "../../../../icons/general/PowerIcon"

const PowerButton: React.FC = () => {
  const [isOn, setIsOn] = useState(false)
  const togglePower = () => {
    setIsOn(!isOn)
  }

  return (
    <div className={styles.powerButton}>
      <div
        className={`${styles.circle} ${isOn ? styles.on : ""}`}
        onClick={togglePower}
      >
        <div className={styles.icon}>
          <PowerIcon />
        </div>
      </div>
    </div>
  )
}

export default PowerButton
