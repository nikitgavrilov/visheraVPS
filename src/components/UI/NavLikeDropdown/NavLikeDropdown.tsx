import React from "react"
import { Link } from "react-router-dom"
import styles from "./NavLikeDropdown.module.scss"
import Arrow from "../../../icons/arrows/Arrow"

interface NavLikeDropdownProps {
  title: string
  icon: React.ReactNode
  link: string
  disabled?: boolean
}

const NavLikeDropdown: React.FC<NavLikeDropdownProps> = ({
  title,
  icon,
  link,
  disabled = false,
}) => {
  if (disabled) {
    return (
      <div
        className={`${styles.link} ${styles.disabled}`}
        aria-disabled="true"
        role="link"
      >
        <div className={styles.title}>
          <h2>{title}</h2>
          {icon}
        </div>
        <div
          className={styles.icon}
          aria-hidden="true"
        >
          <Arrow />
        </div>
      </div>
    )
  }

  return (
    <Link
      to={link}
      className={styles.link}
      role="button"
    >
      <div className={styles.title}>
        <h2>{title}</h2>
        {icon}
      </div>
      <div
        className={styles.icon}
        aria-hidden="true"
      >
        <Arrow />
      </div>
    </Link>
  )
}

export default NavLikeDropdown
