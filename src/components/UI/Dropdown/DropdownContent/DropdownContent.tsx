// components/UI/Dropdown/DropdownContent/DropdownContent.tsx
import styles from "./DropdownContent.module.scss"
import { memo, useMemo } from "react"
import { usePingWithConnection } from "../../../../hooks/tauri/usePingWithConnection"
import PingDisplay from "../../PingDisplay/PingDisplay"
import { IDropdownItem } from "../../../../types/IDropdownItem"
import { IServer } from "../../../../types/IServer"

interface DropdownContentProps {
  content: IDropdownItem[]
  isDropdownActive: boolean
  selectedItem: IDropdownItem
  onSelect: (item: IDropdownItem) => void
  showPing?: boolean
  absolute?: boolean
}

const DropdownContent = memo(
  ({
    content,
    isDropdownActive,
    selectedItem,
    onSelect,
    showPing = false,
    absolute = true,
  }: DropdownContentProps) => {
    const filteredContent = useMemo(
      () => content.filter(item => item.id !== selectedItem.id),
      [content, selectedItem.id]
    )

    return (
      <div className={`${styles.wrapper} ${absolute ? styles.absolute : styles.static}`}>
        <ul className={`${styles.content} ${isDropdownActive ? styles.active : ""}`}>
          {filteredContent.map(server => {
            const isServerItem = (server as IServer).uri !== undefined

            const { ping, loading, error } = usePingWithConnection(
              showPing && isServerItem ? (server as IServer).uri : "",
              showPing && isServerItem ? 2500 : 0
            )

            return (
              <li
                key={server.id}
                className={styles.item}
                onClick={() => onSelect(server)}
              >
                <div className={styles.icon}>{server.icon}</div>
                <h2 className={styles.title}>{server.title}</h2>
                {showPing && isServerItem && (
                  <div className={styles.ping}>
                    <PingDisplay
                      ping={ping}
                      loading={loading}
                      error={error}
                    />
                  </div>
                )}
              </li>
            )
          })}
        </ul>
      </div>
    )
  }
)

DropdownContent.displayName = "DropdownContent"

export default DropdownContent
