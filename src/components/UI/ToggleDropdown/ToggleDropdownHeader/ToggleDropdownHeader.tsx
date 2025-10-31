import React, { Dispatch, SetStateAction } from "react"
import styles from "./ToggleDropdownHeader.module.scss"
import Arrow from "../../../../icons/arrows/Arrow"

interface ToggleDropdownHeaderProps {
  title: string
  isDropdownActive: boolean
  setIsDropdownActive: Dispatch<SetStateAction<boolean>>
}

const ToggleDropdownHeader: React.FC<ToggleDropdownHeaderProps> = ({
  title,
  isDropdownActive,
  setIsDropdownActive,
}) => {
  const toggleDropdown = () => {
    setIsDropdownActive(!isDropdownActive)
  }

  return (
    <div className={styles.wrapper}>
      <div
        className={`${styles.header} ${isDropdownActive ? styles.active : ""}`}
        onClick={toggleDropdown}
      >
        <div className={styles.start}>
          <h2 className={styles.title}>{title}</h2>
        </div>
        <div className={styles.end}>
          <Arrow />
        </div>
      </div>
    </div>
  )
}

export default ToggleDropdownHeader
