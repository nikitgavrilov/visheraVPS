import { useState } from "react"
import styles from "./ToggleDropdown.module.scss"
import ToggleDropdownContent from "./ToggleDropdownContent/ToggleDropdownContent"
import { IToggleItem } from "../../../types/IToggleItem"
import ToggleDropdownHeader from "./ToggleDropdownHeader/ToggleDropdownHeader"

interface ToggleDropdownProps {
  title: string
  items: IToggleItem[]
  onToggle: (id: string | number, isEnabled: boolean) => void
}

const ToggleDropdown = ({ title, items, onToggle }: ToggleDropdownProps) => {
  const [isDropdownActive, setIsDropdownActive] = useState(false)

  return (
    <div className={styles.dropdown}>
      <ToggleDropdownHeader
        title={title}
        items={items}
        isDropdownActive={isDropdownActive}
        setIsDropdownActive={setIsDropdownActive}
      />
      <ToggleDropdownContent
        isDropdownActive={isDropdownActive}
        items={items}
        onToggle={onToggle}
      />
    </div>
  )
}

export default ToggleDropdown
