import React, { Dispatch, SetStateAction } from "react"
import styles from "./DropdownHeader.module.scss"
import Arrow from "../../../../icons/arrows/Arrow"

interface DropdownHeaderProps {
  title: string
  icon: React.ReactNode
  isIconLeft: boolean
  isDropdownActive: boolean
  setIsDropdownActive: Dispatch<SetStateAction<boolean>>
}

const DropdownHeader: React.FC<DropdownHeaderProps> = ({
  title,
  icon,
  isIconLeft = false,
  isDropdownActive,
  setIsDropdownActive,
}) => {
  const toggleDropdown = () => {
    setIsDropdownActive(prev => !prev)
  }

  return (
    <div className={styles.wrapper}>
      <div
        className={`${styles.header} ${isDropdownActive ? styles.active : ""}`}
        onClick={toggleDropdown}
      >
        <div className={styles.start}>
          {isIconLeft ? (
            <>
              <div className={styles.icon}>{icon}</div>
              <h2 className={styles.title}>{title}</h2>
            </>
          ) : (
            <>
              <h2 className={styles.title}>{title}</h2>
              <div className={styles.icon}>{icon}</div>
            </>
          )}
        </div>
        <div className={styles.end}>
          <Arrow />
        </div>
      </div>
    </div>
  )
}

export default DropdownHeader
