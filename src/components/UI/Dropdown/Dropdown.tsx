import React, { useState } from "react"
import styles from "./Dropdown.module.scss"
import DropdownHeader from "./DropdownHeader/DropdownHeader"
import DropdownContent from "./DropdownContent/DropdownContent"
import { ISelectableItem } from "../../../types/ISelectableItem"

interface DropdownProps {
  title: string
  icon: React.ReactNode
  content: ISelectableItem[]
  isIconLeft: boolean
  selectedItem: ISelectableItem
  onSelect: (item: ISelectableItem) => void
  disabled?: boolean
}

const Dropdown: React.FC<DropdownProps> = ({
  title,
  icon,
  content,
  isIconLeft = false,
  selectedItem,
  onSelect,
  disabled = false,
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
