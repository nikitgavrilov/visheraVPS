// components/UI/Dropdown/Dropdown.tsx
import React, { useState } from "react"
import styles from "./Dropdown.module.scss"
import DropdownHeader from "./DropdownHeader/DropdownHeader"
import DropdownContent from "./DropdownContent/DropdownContent"
import { IServer } from "../../../types/IServer"

interface DropdownProps {
  title: string
  icon: React.ReactNode
  content: IServer[]
  isIconLeft: boolean
  selectedItem: IServer
  onSelect: (item: IServer) => void
  disabled?: boolean
  serverUri?: string
  showPing?: boolean // Новый пропс для управления отображением пинга
}

const Dropdown: React.FC<DropdownProps> = ({
  title,
  icon,
  content,
  isIconLeft = false,
  selectedItem,
  onSelect,
  disabled = false,
  serverUri,
  showPing = false, // По умолчанию false
}) => {
  const [isDropdownActive, setIsDropdownActive] = useState(false)

  return (
    <div className={`${styles.dropdown} ${disabled ? styles.disabled : ""}`}>
      <DropdownHeader
        title={title}
        icon={icon}
        isIconLeft={isIconLeft}
        isDropdownActive={isDropdownActive}
        setIsDropdownActive={setIsDropdownActive}
        disabled={disabled}
        serverUri={serverUri}
        showPing={showPing} // Передаем пропс в Header
      />
      {!disabled && (
        <DropdownContent
          content={content}
          isDropdownActive={isDropdownActive}
          selectedItem={selectedItem}
          onSelect={item => {
            onSelect(item)
            setIsDropdownActive(false)
          }}
          showPing={showPing} // Передаем пропс в Content
        />
      )}
    </div>
  )
}

export default Dropdown
