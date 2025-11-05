import styles from "./ToggleDropdownContent.module.scss"
import { IToggleItem } from "../../../../types/IToggleItem"
import ToggleSwitcher from "../../ToggleSwitcher/ToggleSwitcher"

interface ToggleDropdownContentProps {
  items: IToggleItem[]
  isDropdownActive: boolean
  onToggle: (id: string | number, isEnabled: boolean) => void
  disabled?: boolean
}

const ToggleDropdownContent = ({
  items,
  isDropdownActive,
  onToggle,
  disabled,
}: ToggleDropdownContentProps) => {
  return (
    <div className={styles.wrapper}>
      <ul className={`${styles.content} ${isDropdownActive ? styles.active : ""}`}>
        {items.map(item => (
          <li
            key={item.id}
            className={styles.item}
          >
            <ToggleSwitcher
              title={item.title}
              icon={item.icon}
              isActive={item.isEnabled}
              onToggle={isActive => onToggle(item.id, isActive)}
              disabled={disabled}
            />
          </li>
        ))}
      </ul>
    </div>
  )
}

export default ToggleDropdownContent
