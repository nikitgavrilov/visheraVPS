// SelectServer.tsx
import React from "react"
import styles from "./SelectServer.module.scss"
import { useTranslation } from "react-i18next"
import { IServer } from "../../../../types/IServer"
import { ISelectableItem } from "../../../../types/ISelectableItem"
import Dropdown from "../../../UI/Dropdown/Dropdown"

interface SelectServerProps {
  selectedServer: IServer | null
  onServerSelect: (server: IServer) => void
  servers: IServer[]
  loading: boolean
  isEmpty: boolean
  isUnauthorized: boolean
<<<<<<< HEAD
  disabled?: boolean // Добавлено свойство disabled
=======
  disabled?: boolean // Добавляем пропс disabled
>>>>>>> test-backend
}

const UNAUTHORIZED_ITEM: ISelectableItem = {
  id: "-1",
  title: "Unauthorized user",
  icon: <div>🔒</div>,
}

const LOADING_ITEM: ISelectableItem = {
  id: "-2",
  title: "Loading...",
  icon: <div>⏳</div>,
}

const EMPTY_ITEM: ISelectableItem = {
  id: "-3",
  title: "No servers available",
  icon: <div>⚠️</div>,
}

const SelectServer: React.FC<SelectServerProps> = ({
  selectedServer,
  onServerSelect,
  servers,
  loading,
  isEmpty,
  isUnauthorized,
<<<<<<< HEAD
  disabled = false, // Значение по умолчанию
=======
  disabled = false, // Добавляем пропс disabled
>>>>>>> test-backend
}) => {
  const { t } = useTranslation()

  const handleServerSelect = (item: ISelectableItem) => {
<<<<<<< HEAD
    if (disabled) {
      console.log("🔒 [SelectServer] Component is disabled, ignoring server selection")
      return
    }
=======
    if (disabled) return // Добавляем проверку на disabled
>>>>>>> test-backend
    const selected = servers.find((server: IServer) => server.id === item.id)
    if (selected) {
      console.log("🎯 [SelectServer] Manual server selection:", selected.title)
      onServerSelect(selected)
    }
  }

  const selectableServers: ISelectableItem[] = servers.map((server: IServer) => ({
    id: server.id,
    title: server.title,
    icon: server.icon,
  }))

  const getDropdownProps = () => {
    if (disabled) {
      return {
        title: selectedServer?.title || "Select Server",
        icon: selectedServer?.icon || <div>🌐</div>,
        content: [] as ISelectableItem[],
        selectedItem: selectedServer
          ? {
              id: selectedServer.id,
              title: selectedServer.title,
              icon: selectedServer.icon,
            }
          : { id: "-4", title: "Select Server", icon: <div>🌐</div> },
        disabled: true,
      }
    }

    if (isUnauthorized) {
      return {
        title: UNAUTHORIZED_ITEM.title,
        icon: UNAUTHORIZED_ITEM.icon,
        content: [] as ISelectableItem[],
        selectedItem: UNAUTHORIZED_ITEM,
        disabled: true,
      }
    }

    if (loading) {
      return {
        title: t("loading") || LOADING_ITEM.title,
        icon: LOADING_ITEM.icon,
        content: [] as ISelectableItem[],
        selectedItem: LOADING_ITEM,
        disabled: true,
      }
    }

    if (isEmpty) {
      return {
        title: EMPTY_ITEM.title,
        icon: EMPTY_ITEM.icon,
        content: [] as ISelectableItem[],
        selectedItem: EMPTY_ITEM,
        disabled: true,
      }
    }

    const selectedItem = selectedServer
      ? {
          id: selectedServer.id,
          title: selectedServer.title,
          icon: selectedServer.icon,
        }
      : selectableServers[0] // Всегда есть хотя бы один сервер

    return {
      title: selectedItem.title,
      icon: selectedItem.icon,
      content: selectableServers,
      selectedItem,
      disabled: disabled, // Передаем состояние disabled в Dropdown
    }
  }

  const dropdownProps = getDropdownProps()

  return (
    <div className={`${styles.selectServer} ${disabled ? styles.operationDisabled : ""}`}>
      <h2 className={styles.title}>{t("selectServer")}</h2>
      <Dropdown
        {...dropdownProps}
        isIconLeft={true}
        onSelect={handleServerSelect}
      />
      {isEmpty && !loading && (
        <div className={styles.warning}>No servers with valid configuration found</div>
      )}
    </div>
  )
}

export default SelectServer
