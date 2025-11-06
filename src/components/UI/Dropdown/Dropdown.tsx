// Dropdown.tsx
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
  disabled?: boolean // Добавляем пропс disabled
}

const Dropdown = ({
  title,
  icon,
  isIconLeft = false,
  content,
  selectedItem,
  onSelect,
  disabled = false, // Значение по умолчанию
}: DropdownProps) => {
  const [isDropdownActive, setIsDropdownActive] = useState(false)

  // Если dropdown отключен, не позволяем открывать его
  // const handleToggle = () => {
  //   if (!disabled) {
  //     setIsDropdownActive(prev => !prev)
  //   }
  // }

  return (
    <div className={`${styles.dropdown} ${disabled ? styles.disabled : ""}`}>
      <DropdownHeader
        title={title}
        icon={icon}
        isIconLeft={isIconLeft}
        isDropdownActive={isDropdownActive}
        setIsDropdownActive={setIsDropdownActive}
        disabled={disabled} // Передаем пропс в Header
      />
      {!disabled && ( // Показываем контент только если не disabled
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
