import React, { useState } from "react"
import styles from "./ToggleSwitcher.module.scss"

interface ToggleSwitcherProps {
  title: string
  placeholder: string
}

const ToggleSwitcher: React.FC<ToggleSwitcherProps> = ({ title, placeholder }) => {
  const [isSwitcherActive, setIsSwitcherActive] = useState(false)

  return (
    <div className={styles.field}>
      <div className={styles.info}>
        <p className={styles.text}>{title}</p>
        <p className={styles.placeholder}>{placeholder}</p>
      </div>
      <div
        onClick={() => setIsSwitcherActive(!isSwitcherActive)}
        className={isSwitcherActive ? `${styles.switcher} ${styles.active}` : styles.switcher}
      >
        <div className={styles.circle} />
      </div>
    </div>
  )
}

export default ToggleSwitcher
