import React, { useCallback } from "react"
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
  const handleClick = useCallback(() => {
    if (!disabled) {
      onToggle(!isActive)
    }
  }, [disabled, isActive, onToggle])

  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault()
        if (!disabled) {
          onToggle(!isActive)
        }
      }
    },
    [disabled, isActive, onToggle]
  )

  return (
    <div className={styles.field}>
      <div className={styles.info}>
        {icon && <div className={styles.icon}>{icon}</div>}
        <p className={styles.text}>{title}</p>
        {placeholder && <p className={styles.placeholder}>{placeholder}</p>}
      </div>
      <div
        onClick={handleClick}
        onKeyDown={handleKeyDown}
        className={`${styles.switcher} ${isActive ? styles.active : ""} ${
          disabled ? styles.disabled : ""
        }`}
        tabIndex={disabled ? -1 : 0}
        role="switch"
        aria-checked={isActive}
        aria-label={`${title} - ${isActive ? "enabled" : "disabled"}`}
      >
        <div className={styles.circle} />
      </div>
    </div>
  )
}

export default ToggleSwitcher
