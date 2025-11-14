// components/UI/Dropdown/DropdownHeader/DropdownHeader.tsx
import React, { Dispatch, SetStateAction } from "react"
import styles from "./DropdownHeader.module.scss"
import Arrow from "../../../../icons/arrows/Arrow"
import { usePingWithConnection } from "../../../../hooks/tauri/usePingWithConnection"
import PingDisplay from "../../PingDisplay/PingDisplay"

interface DropdownHeaderProps {
  title: string
  icon: React.ReactNode
  isIconLeft: boolean
  isDropdownActive: boolean
  setIsDropdownActive: Dispatch<SetStateAction<boolean>>
  disabled?: boolean
  serverUri?: string
  showPing?: boolean // Новый пропс
}

const DropdownHeader: React.FC<DropdownHeaderProps> = ({
  title,
  icon,
  isIconLeft = false,
  isDropdownActive,
  setIsDropdownActive,
  disabled = false,
  serverUri,
  showPing = false, // По умолчанию false
}) => {
  // Используем хук с учетом подключения только если showPing = true
  const { ping, loading, error } = usePingWithConnection(
    showPing ? serverUri || "" : "",
    showPing ? 3000 : 0
  )

  const toggleDropdown = () => {
    if (!disabled) {
      setIsDropdownActive(prev => !prev)
    }
  }

  return (
    <div className={styles.wrapper}>
      <div
        className={`${styles.header} ${isDropdownActive ? styles.active : ""} ${
          disabled ? styles.disabled : ""
        }`}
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
        <div className={styles.middle}>
          {showPing &&
            serverUri && ( // Показываем пинг только если showPing = true
              <PingDisplay
                ping={ping}
                loading={loading}
                error={error}
              />
            )}
        </div>
        {!disabled && (
          <div className={styles.end}>
            <Arrow />
          </div>
        )}
      </div>
    </div>
  )
}

export default DropdownHeader
