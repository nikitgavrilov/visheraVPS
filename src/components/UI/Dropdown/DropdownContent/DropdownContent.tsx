// components/UI/Dropdown/DropdownContent/DropdownContent.tsx
import styles from "./DropdownContent.module.scss"
import { memo, useMemo } from "react"
import { usePingWithConnection } from "../../../../hooks/tauri/usePingWithConnection"
import PingDisplay from "../../PingDisplay/PingDisplay"
import { IServer } from "../../../../types/IServer"

interface DropdownContentProps {
  content: IServer[]
  isDropdownActive: boolean
  selectedItem: IServer
  onSelect: (item: IServer) => void
  showPing?: boolean // Новый пропс
}

const DropdownContent = memo(
  ({
    content,
    isDropdownActive,
    selectedItem,
    onSelect,
    showPing = false,
  }: DropdownContentProps) => {
    const filteredContent = useMemo(
      () => content.filter(item => item.id !== selectedItem.id),
      [content, selectedItem.id]
    )

    return (
      <div className={styles.wrapper}>
        <ul className={`${styles.content} ${isDropdownActive ? styles.active : ""}`}>
          {filteredContent.map(server => {
            // Используем хук с учетом подключения только если showPing = true
            const { ping, loading, error } = usePingWithConnection(
              showPing ? server.uri : "",
              showPing ? 2500 : 0
            )

            return (
              <li
                key={server.id}
                className={styles.item}
                onClick={() => onSelect(server)}
              >
                <div className={styles.icon}>{server.icon}</div>
                <h2 className={styles.title}>{server.title}</h2>
                <div className={styles.ping}>
                  {showPing && ( // Показываем пинг только если showPing = true
                    <PingDisplay
                      ping={ping}
                      loading={loading}
                      error={error}
                    />
                  )}
                </div>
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
