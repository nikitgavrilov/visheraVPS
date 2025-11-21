// components/UI/Dropdown/Dropdown.tsx
import React, { useState, useRef } from "react"
import styles from "./Dropdown.module.scss"
import DropdownHeader from "./DropdownHeader/DropdownHeader"
import DropdownContent from "./DropdownContent/DropdownContent"
import { IDropdownItem } from "../../../types/IDropdownItem"
import { useClickOutside } from "../../../hooks/useClickOutside"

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

  // Создаем ссылку на корневой элемент дропдауна
  const dropdownRef = useRef<HTMLDivElement>(null)

  // Закрываем меню, если клик был снаружи этого элемента
  useClickOutside(dropdownRef, () => {
    if (isDropdownActive) setIsDropdownActive(false)
  })

  return (
    <div
      ref={dropdownRef} // Привязываем ref сюда
      className={`${styles.dropdown} ${disabled ? styles.disabled : ""}`}
    >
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
