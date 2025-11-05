import React from "react"
import styles from "./ToggleSwitcher.module.scss"

interface ToggleSwitcherProps {
  title: string
  placeholder?: string
  icon?: React.ReactNode
  isActive: boolean
  onToggle: (isActive: boolean) => void
  disabled?: boolean
}

const ToggleSwitcher: React.FC<ToggleSwitcherProps> = ({
  title,
  placeholder,
  icon,
  isActive,
  onToggle,
  disabled = false,
}) => {
  const handleClick = () => {
    if (!disabled) {
      onToggle(!isActive)
    }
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
        className={`${styles.switcher} ${isActive ? styles.active : ""} ${
          disabled ? styles.disabled : ""
        }`}
      >
        <div className={styles.circle} />
      </div>
    </div>
  )
}

export default ToggleSwitcher
