// components/UI/SelectServer/SelectServer.tsx
import React, { useState, useEffect } from "react"
import styles from "./SelectServer.module.scss"
import FlagUSA from "../../../../icons/flags/FlagUSA"
import Dropdown from "../../../UI/Dropdown/Dropdown"
import { IServer } from "../../../../types/IServer"
import { useTranslation } from "react-i18next"
import { useAuth } from "../../../../hooks/tauri/useAuth"
import FlagKazakhstan from "../../../../icons/flags/FlagKazakhstan"
import FlagHK from "../../../../icons/flags/FlagHK"
import FlagNetherlands from "../../../../icons/flags/FlagNetherlands"
import FlagSerbia from "../../../../icons/flags/FlagSerbia"
import FlagGermany from "../../../../icons/flags/FlagGermany"
import FlagFinland from "../../../../icons/flags/FlagFinland"
import FlagKorea from "../../../../icons/flags/FlagKorea"
import { useAvailableLocations } from "../../../../hooks/tauri/useAvailableLocations"
import { ISelectableItem } from "../../../../types/ISelectableItem"

interface SelectServerProps {
  selectedServer: IServer | null
  onServerSelect: (server: IServer) => void
}

// Маппинг названий локаций на иконки
const locationIcons: Record<string, React.ReactNode> = {
  USA: <FlagUSA />,
  Netherlands: <FlagNetherlands />,
  Germany: <FlagGermany />,
  Finland: <FlagFinland />,
  Serbia: <FlagSerbia />,
  Korea: <FlagKorea />,
  Kazakhstan: <FlagKazakhstan />,
  "Hong Kong": <FlagHK />,
}

const SelectServer: React.FC<SelectServerProps> = ({ selectedServer, onServerSelect }) => {
  const [servers, setServers] = useState<IServer[]>([])
  const { t } = useTranslation()
  const { isAuthenticated } = useAuth() // Убрали неиспользуемый user
  const { locations, loading, error } = useAvailableLocations()

  // Преобразование локаций в формат IServer
  useEffect(() => {
    console.log("🔄 [SelectServer] Processing locations:", {
      locationsCount: locations.length,
      locations,
      loading,
      error,
    })

    if (locations.length > 0) {
      const serverList: IServer[] = locations.map(([title, uri]) => ({
        id: title,
        title,
        icon: locationIcons[title] || <div>🌐</div>,
        uri, // Добавляем URI
      }))

      console.log("✅ [SelectServer] Converted servers:", serverList)
      setServers(serverList)

      // Устанавливаем первый сервер по умолчанию, если ничего не выбрано
      if (!selectedServer && serverList.length > 0) {
        console.log("🎯 [SelectServer] Setting default server:", serverList[0])
        onServerSelect(serverList[0])
      }
    } else if (!loading && locations.length === 0) {
      console.log("⚠️ [SelectServer] No locations received from backend")
    }
  }, [locations, loading, error, selectedServer, onServerSelect])

  // Функция для преобразования ISelectableItem обратно в IServer
  const handleServerSelect = (item: ISelectableItem) => {
    // Находим полный объект IServer по id
    const selectedServer = servers.find(server => server.id === item.id)
    if (selectedServer) {
      console.log("🎯 [SelectServer] Server selected:", selectedServer)
      onServerSelect(selectedServer)
    } else {
      console.error("Selected server not found in servers list")
    }
  }

  // Преобразуем IServer в ISelectableItem для Dropdown
  const selectableServers: ISelectableItem[] = servers.map(server => ({
    id: server.id,
    title: server.title,
    icon: server.icon,
  }))

  // Заглушка для неаутентифицированных пользователей
  const placeholderServer: ISelectableItem = {
    id: "-1",
    title: "Unathorized user",
    icon: <div>🔒</div>,
  }

  // Selected item для Dropdown (без uri)
  const selectedItemForDropdown: ISelectableItem = selectedServer
    ? { id: selectedServer.id, title: selectedServer.title, icon: selectedServer.icon }
    : placeholderServer

  if (!isAuthenticated) {
    return (
      <div className={styles.selectServer}>
        <h2 className={styles.title}>{t("authMessage")}</h2>
        <Dropdown
          title={placeholderServer.title}
          icon={placeholderServer.icon}
          content={[]}
          isIconLeft={true}
          selectedItem={placeholderServer}
          onSelect={() => {}}
          disabled={true}
        />
      </div>
    )
  }

  if (loading) {
    return (
      <div className={styles.selectServer}>
        <h2 className={styles.title}>{t("selectServer")}</h2>
        <Dropdown
          title={t("loading") || "Loading..."}
          icon={<div>⏳</div>}
          content={[]}
          isIconLeft={true}
          selectedItem={{
            id: "-2",
            title: t("loading") || "Loading...",
            icon: <div>⏳</div>,
          }}
          onSelect={() => {}}
          disabled={true}
        />
      </div>
    )
  }

  return (
    <div className={styles.selectServer}>
      <h2 className={styles.title}>{t("selectServer")}</h2>
      <Dropdown
        title={selectedItemForDropdown.title}
        icon={selectedItemForDropdown.icon}
        content={selectableServers}
        isIconLeft={true}
        selectedItem={selectedItemForDropdown}
        onSelect={handleServerSelect}
        disabled={!isAuthenticated || servers.length === 0}
      />
    </div>
  )
}

export default SelectServer
