// NavLikeDropdown.tsx
import React from "react"
import styles from "./NavLikeDropdown.module.scss"
import Arrow from "../../../icons/arrows/Arrow"
import { Link } from "react-router-dom"

interface NavLikeDropdownProps {
  title: string
  icon: React.ReactNode
  link: string
  disabled?: boolean // Добавляем пропс disabled
}

const NavLikeDropdown: React.FC<NavLikeDropdownProps> = ({
  title,
  icon,
  link,
  disabled = false,
}) => {
  // Если отключено, используем div вместо Link
  if (disabled) {
    return (
      <div className={`${styles.link} ${styles.disabled}`}>
        <div className={styles.title}>
          <h2>{title}</h2>
          {icon}
        </div>
        <div className={styles.icon}>
          <Arrow />
        </div>
      </div>
    )
  }

  // Если не отключено, используем обычный Link
  return (
    <Link
      to={link}
      className={styles.link}
    >
      <div className={styles.title}>
        <h2>{title}</h2>
        {icon}
      </div>
      <div className={styles.icon}>
        <Arrow />
      </div>
    </Link>
  )
}

export default NavLikeDropdown
