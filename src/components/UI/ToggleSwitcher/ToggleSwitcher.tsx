import React from "react"
import styles from "./ToggleSwitcher.module.scss"

interface ToggleSwitcherProps {
  title: string
  placeholder?: string
  icon?: React.ReactNode
  isActive: boolean
  onToggle: (isActive: boolean) => void
}

const ToggleSwitcher: React.FC<ToggleSwitcherProps> = ({
  title,
  placeholder,
  icon,
  isActive,
  onToggle,
}) => {
  const handleClick = () => {
    onToggle(!isActive)
  }

  return (
    <div className={styles.field}>
      <div className={styles.info}>
        {icon && <div className={styles.icon}>{icon}</div>}
        <p className={styles.text}>{title}</p>
        {placeholder && <p className={styles.placeholder}>{placeholder}</p>}
      </div>
      <div
        onClick={handleClick}
        className={isActive ? `${styles.switcher} ${styles.active}` : styles.switcher}
      >
        <div className={styles.circle} />
      </div>
    </div>
  )
}

export default ToggleSwitcher
