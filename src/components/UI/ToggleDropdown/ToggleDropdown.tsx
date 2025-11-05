import { useState } from "react"
import styles from "./ToggleDropdown.module.scss"
import ToggleDropdownContent from "./ToggleDropdownContent/ToggleDropdownContent"
import { IToggleItem } from "../../../types/IToggleItem"
import ToggleDropdownHeader from "./ToggleDropdownHeader/ToggleDropdownHeader"

interface ToggleDropdownProps {
  title: string
  items: IToggleItem[]
  onToggle: (id: string | number, isEnabled: boolean) => void
  disabled?: boolean
}

const ToggleDropdown = ({ title, items, onToggle, disabled = false }: ToggleDropdownProps) => {
  const [isDropdownActive, setIsDropdownActive] = useState(false)

  const toggleDropdown = () => {
    if (!disabled) {
      setIsDropdownActive(prev => !prev)
    }
  }

  return (
    <div className={styles.dropdown}>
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
