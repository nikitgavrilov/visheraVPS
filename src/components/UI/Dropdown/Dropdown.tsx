// components/UI/Dropdown/Dropdown.tsx
import React, { useState } from "react"
import styles from "./Dropdown.module.scss"
import DropdownHeader from "./DropdownHeader/DropdownHeader"
import DropdownContent from "./DropdownContent/DropdownContent"
import { IDropdownItem } from "../../../types/IDropdownItem"

interface DropdownProps {
  title: string
  icon: React.ReactNode
  content: IDropdownItem[]
  isIconLeft: boolean
  selectedItem: IDropdownItem
  onSelect: (item: IDropdownItem) => void
  disabled?: boolean
  serverUri?: string
  showPing?: boolean
  absoluteContent?: boolean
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
  showPing = false,
  absoluteContent = true,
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
        showPing={showPing}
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
          showPing={showPing}
          absolute={absoluteContent}
        />
      )}
    </div>
  )
}

export default Dropdown
