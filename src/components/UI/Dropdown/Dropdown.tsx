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
  serverUri?: string // добавляем URI для пинга в заголовке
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
        serverUri={serverUri} // передаем URI для пинга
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
        />
      )}
    </div>
  )
}

export default Dropdown
