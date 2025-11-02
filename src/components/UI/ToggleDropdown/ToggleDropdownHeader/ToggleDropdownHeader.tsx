import React, { Dispatch, SetStateAction } from "react"
import styles from "./ToggleDropdownHeader.module.scss"
import Arrow from "../../../../icons/arrows/Arrow"
import { IToggleItem } from "../../../../types/IToggleItem"

interface ToggleDropdownHeaderProps {
  title: string
  items: IToggleItem[]
  isDropdownActive: boolean
  setIsDropdownActive: Dispatch<SetStateAction<boolean>>
  disabled: boolean
}

const ToggleDropdownHeader: React.FC<ToggleDropdownHeaderProps> = ({
  title,
  items,
  isDropdownActive,
  setIsDropdownActive,
  disabled,
}) => {
  const toggleDropdown = () => {
    if (!disabled) {
      setIsDropdownActive(!isDropdownActive)
    }
  }

  const hasEnabledItem = items.some(item => item.isEnabled)

  const enabledItemsText = items
    .filter(item => item.isEnabled)
    .map(item => (
      <span
        key={item.id}
        className={styles.serviceItem}
      >
        {item.icon}
        <span className={styles.serviceName}>{item.title}</span>
      </span>
    ))

  return (
    <div className={`${styles.wrapper} ${disabled ? styles.disabled : ""}`}>
      <div
        className={`${styles.header} ${isDropdownActive ? styles.active : ""}`}
        onClick={toggleDropdown}
      >
        <ul className={styles.start}>
          {!hasEnabledItem && <h2 className={styles.title}>{title}</h2>}
          {hasEnabledItem && (
            <div className={styles.enabledServicesContainer}>{enabledItemsText}</div>
          )}
        </ul>
        <div className={styles.end}>
          <Arrow />
        </div>
      </div>
    </div>
  )
}

export default ToggleDropdownHeader
