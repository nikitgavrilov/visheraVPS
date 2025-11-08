// components/UI/Dropdown/Dropdown.tsx
import React, { useState } from "react"
import styles from "./Dropdown.module.scss"
import DropdownHeader from "./DropdownHeader/DropdownHeader"
import DropdownContent from "./DropdownContent/DropdownContent"
import { ISelectableItem } from "../../../types/ISelectableItem"

interface DropdownProps {
  title: string
  icon: React.ReactNode
  isIconLeft: boolean
  content: ISelectableItem[]
  selectedItem: ISelectableItem
  onSelect: (item: ISelectableItem) => void
  disabled?: boolean
}

const Dropdown = ({
  title,
  icon,
  isIconLeft = false,
  content,
  selectedItem,
  onSelect,
  disabled = false,
}: DropdownProps) => {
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
