// ToggleDropdown.tsx:
import { useState, useRef } from "react"
import styles from "./ToggleDropdown.module.scss"
import ToggleDropdownContent from "./ToggleDropdownContent/ToggleDropdownContent"
import { IToggleItem } from "../../../types/IToggleItem"
import ToggleDropdownHeader from "./ToggleDropdownHeader/ToggleDropdownHeader"
import { useClickOutside } from "../../../hooks/useClickOutside"

interface ToggleDropdownProps {
  title: string
  items: IToggleItem[]
  onToggle: (id: string | number, isEnabled: boolean) => void
  disabled?: boolean
}

const ToggleDropdown = ({ title, items, onToggle, disabled = false }: ToggleDropdownProps) => {
  const [isDropdownActive, setIsDropdownActive] = useState(false)

  // Создаем ссылку
  const toggleDropdownRef = useRef<HTMLDivElement>(null)

  // Обрабатываем клик снаружи
  useClickOutside(toggleDropdownRef, () => {
    if (isDropdownActive) setIsDropdownActive(false)
  })

  const toggleDropdown = () => {
    if (!disabled) {
      setIsDropdownActive(prev => !prev)
    }
  }

  return (
    <div
      ref={toggleDropdownRef} // Привязываем ref
      className={styles.dropdown}
    >
      <ToggleDropdownHeader
        title={title}
        items={items}
        isDropdownActive={isDropdownActive}
        setIsDropdownActive={toggleDropdown}
        disabled={disabled}
      />
      <ToggleDropdownContent
        isDropdownActive={isDropdownActive}
        items={items}
        onToggle={onToggle}
        disabled={disabled}
      />
    </div>
  )
}

export default ToggleDropdown
