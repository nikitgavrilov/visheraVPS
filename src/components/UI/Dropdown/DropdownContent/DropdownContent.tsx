// components/UI/Dropdown/DropdownContent/DropdownContent.tsx
import { ISelectableItem } from "../../../../types/ISelectableItem"
import styles from "./DropdownContent.module.scss"
import { memo } from "react"

interface DropdownContentProps {
  content: ISelectableItem[]
  isDropdownActive: boolean
  selectedItem: ISelectableItem
  onSelect: (item: ISelectableItem) => void
}

const DropdownContent = memo(
  ({ content, isDropdownActive, selectedItem, onSelect }: DropdownContentProps) => {
    const filteredContent = content.filter(item => item.id !== selectedItem.id)

    return (
      <div className={styles.wrapper}>
        <ul className={`${styles.content} ${isDropdownActive ? styles.active : ""}`}>
          {filteredContent.map(item => (
            <li
              key={item.id}
              className={styles.item}
              onClick={() => onSelect(item)}
            >
              <div className={styles.icon}>{item.icon}</div>
              <h2 className={styles.title}>{item.title}</h2>
            </li>
          ))}
        </ul>
      </div>
    )
  }
)

DropdownContent.displayName = "DropdownContent"

export default DropdownContent
