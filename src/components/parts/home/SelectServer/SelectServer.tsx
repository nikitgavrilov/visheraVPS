// C:\Projects\current\Vishera\src\components\parts\home\SelectServer\SelectServer.tsx

import React from "react"
import styles from "./SelectServer.module.scss"
import { useTranslation } from "react-i18next"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import { IServer } from "../../../../types/IServer"
import { IDropdownItem, isServer } from "../../../../types/IDropdownItem"
import { useAppDispatch, useAppSelector } from "../../../../store/hooks"
import { setSelectedServerId } from "../../../../store/slices/servers.slice"

interface SelectServerProps {
  loading: boolean
  isEmpty: boolean
  isUnauthorized: boolean
  disabled?: boolean
}

// Константы для состояний
const STATUS_ITEMS = {
  UNAUTHORIZED: { id: "-1", title: "Unauthorized user", icon: <div>🔒</div>, uri: "" },
  LOADING: { id: "-2", title: "Loading...", icon: <div>⏳</div>, uri: "" },
  EMPTY: { id: "-3", title: "No servers available", icon: <div>⚠️</div>, uri: "" },
  DEFAULT: { id: "-4", title: "Select Server", icon: <div>🌐</div>, uri: "" },
} as const

const SelectServer: React.FC<SelectServerProps> = ({
  loading,
  isEmpty,
  isUnauthorized,
  disabled = false,
}) => {
  const { t } = useTranslation()
  const dispatch = useAppDispatch()

  // Берем данные из Redux
  const { list: servers, selectedServerId } = useAppSelector(state => state.servers)
  const selectedServer = servers.find(s => s.id === selectedServerId) || null

  const handleServerSelect = (item: IDropdownItem) => {
    if (disabled) return
    if (isServer(item)) {
      // Сохраняем ID в Redux
      dispatch(setSelectedServerId(item.id as string))
    }
  }

  const getDropdownState = () => {
    if (isUnauthorized) {
      return { item: STATUS_ITEMS.UNAUTHORIZED, list: [], disabled: true, showPing: false }
    }
    if (loading) {
      return {
        item: { ...STATUS_ITEMS.LOADING, title: t("loading") },
        list: [],
        disabled: true,
        showPing: false,
      }
    }
    if (isEmpty) {
      return { item: STATUS_ITEMS.EMPTY, list: [], disabled: true, showPing: false }
    }

    // Нормальное состояние
    return {
      item: selectedServer || STATUS_ITEMS.DEFAULT,
      list: servers,
      disabled: disabled,
      showPing: true,
    }
  }

  const { item, list, disabled: isDropdownDisabled, showPing } = getDropdownState()

  // Принудительно блокируем, если передан проп disabled (например, идет подключение)
  const finalDisabled = disabled || isDropdownDisabled

  return (
    <div className={`${styles.selectServer} ${finalDisabled ? styles.operationDisabled : ""}`}>
      <h2 className={styles.title}>{t("selectServer")}</h2>
      <Dropdown
        title={item.title}
        icon={item.icon}
        content={list}
        isIconLeft={true}
        selectedItem={item}
        onSelect={handleServerSelect}
        disabled={finalDisabled}
        serverUri={(item as IServer).uri}
        showPing={showPing}
        absoluteContent={true}
      />
      {isEmpty && !loading && !isUnauthorized && (
        <div className={styles.warning}>No servers with valid configuration found</div>
      )}
    </div>
  )
}

export default SelectServer
