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
}

const Dropdown = ({
  title,
  icon,
  isIconLeft = false,
  content,
  selectedItem,
  onSelect,
}: DropdownProps) => {
  const [isDropdownActive, setIsDropdownActive] = useState(false)

  return (
    <div className={styles.dropdown}>
      <DropdownHeader
        title={title}
        icon={icon}
        isIconLeft={isIconLeft}
        isDropdownActive={isDropdownActive}
        setIsDropdownActive={setIsDropdownActive}
      />
      <DropdownContent
        content={content}
        isDropdownActive={isDropdownActive}
        selectedItem={selectedItem}
        onSelect={item => {
          onSelect(item)
          setIsDropdownActive(false)
        }}
      />
    </div>
  )
}

export default Dropdown
