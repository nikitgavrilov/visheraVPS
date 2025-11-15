// components/parts/home/SelectServer/SelectServer.tsx
import React from "react"
import styles from "./SelectServer.module.scss"
import { useTranslation } from "react-i18next"
import { IServer } from "../../../../types/IServer"
import Dropdown from "../../../UI/Dropdown/Dropdown"

interface SelectServerProps {
  selectedServer: IServer | null
  onServerSelect: (server: IServer) => void
  servers: IServer[]
  loading: boolean
  isEmpty: boolean
  isUnauthorized: boolean
  disabled?: boolean
}

const UNAUTHORIZED_ITEM: IServer = {
  id: "-1",
  title: "Unauthorized user",
  icon: <div>🔒</div>,
  uri: "",
}

const LOADING_ITEM: IServer = {
  id: "-2",
  title: "Loading...",
  icon: <div>⏳</div>,
  uri: "",
}

const EMPTY_ITEM: IServer = {
  id: "-3",
  title: "No servers available",
  icon: <div>⚠️</div>,
  uri: "",
}

const SelectServer: React.FC<SelectServerProps> = ({
  selectedServer,
  onServerSelect,
  servers,
  loading,
  isEmpty,
  isUnauthorized,
  disabled = false,
}) => {
  const { t } = useTranslation()

  const handleServerSelect = (item: IServer) => {
    if (disabled) return
    const selected = servers.find((server: IServer) => server.id === item.id)
    if (selected) {
      console.log("🎯 [SelectServer] Manual server selection:", selected.title)
      onServerSelect(selected)
    }
  }

  const getDropdownProps = () => {
    if (disabled) {
      return {
        title: selectedServer?.title || "Select Server",
        icon: selectedServer?.icon || <div>🌐</div>,
        content: [] as IServer[],
        selectedItem: selectedServer
          ? selectedServer
          : { id: "-4", title: "Select Server", icon: <div>🌐</div>, uri: "" },
        serverUri: selectedServer?.uri,
        showPing: true,
        disabled: true,
        absoluteContent: true, // Явно указываем абсолютное позиционирование для Home
      }
    }

    if (isUnauthorized) {
      return {
        title: UNAUTHORIZED_ITEM.title,
        icon: UNAUTHORIZED_ITEM.icon,
        content: [] as IServer[],
        selectedItem: UNAUTHORIZED_ITEM,
        serverUri: undefined,
        showPing: false,
        disabled: true,
        absoluteContent: true, // Явно указываем абсолютное позиционирование для Home
      }
    }

    if (loading) {
      return {
        title: t("loading") || LOADING_ITEM.title,
        icon: LOADING_ITEM.icon,
        content: [] as IServer[],
        selectedItem: LOADING_ITEM,
        serverUri: undefined,
        showPing: false,
        disabled: true,
        absoluteContent: true, // Явно указываем абсолютное позиционирование для Home
      }
    }

    if (isEmpty) {
      return {
        title: EMPTY_ITEM.title,
        icon: EMPTY_ITEM.icon,
        content: [] as IServer[],
        selectedItem: EMPTY_ITEM,
        serverUri: undefined,
        showPing: false,
        disabled: true,
        absoluteContent: true, // Явно указываем абсолютное позиционирование для Home
      }
    }

    const selectedItem = selectedServer || servers[0]

    return {
      title: selectedItem.title,
      icon: selectedItem.icon,
      content: servers,
      selectedItem,
      serverUri: selectedItem.uri,
      showPing: true,
      disabled: disabled,
      absoluteContent: true, // Явно указываем абсолютное позиционирование для Home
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
