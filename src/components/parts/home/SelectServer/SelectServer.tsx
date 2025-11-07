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

const SelectServer: React.FC = () => {
  const [selectedServer, setSelectedServer] = useState<IServer | null>(null)
  const [servers, setServers] = useState<IServer[]>([])
  const { t } = useTranslation()
  const { isAuthenticated, user } = useAuth()
  const { locations, loading, error } = useAvailableLocations()

  // Логируем состояние аутентификации
  useEffect(() => {
    console.log("🔐 [SelectServer] Auth state:", {
      isAuthenticated,
      user: user ? `${user.user_id} (sub until: ${user.subscription_valid_until})` : "null",
    })
  }, [isAuthenticated, user])

  // Преобразование локаций в формат IServer
  useEffect(() => {
    console.log("🔄 [SelectServer] Processing locations:", {
      locationsCount: locations.length,
      locations,
      loading,
      error,
    })

    if (locations.length > 0) {
      const serverList: IServer[] = locations.map(([title, uri], index) => ({
        id: title,
        title,
        icon: locationIcons[title] || <div>🌐</div>,
      }))

      console.log("✅ [SelectServer] Converted servers:", serverList)
      setServers(serverList)

      if (!selectedServer && serverList.length > 0) {
        console.log("🎯 [SelectServer] Setting default server:", serverList[0])
        setSelectedServer(serverList[0])
      }
    } else if (!loading && locations.length === 0) {
      console.log("⚠️ [SelectServer] No locations received from backend")
    }
  }, [locations, loading, error, selectedServer])

  const handleServerSelect = (server: IServer) => {
    console.log("🎯 [SelectServer] Server selected:", server)
    setSelectedServer(server)
  }

  // Заглушка для неаутентифицированных пользователей
  const placeholderServer: IServer = {
    id: -1,
    title: t("selectServerPlaceholder") || "Select Server",
    icon: <div>🔒</div>,
  }

  // Показываем ошибку, если есть
  if (error) {
    console.log("❌ [SelectServer] Rendering error state:", error)
    return (
      <div className={styles.selectServer}>
        <h2 className={styles.title}>{t("selectServer")}</h2>
        <div className={styles.error}>
          Failed to load servers: {error}
          <button
            onClick={() => window.location.reload()}
            className={styles.retryButton}
          >
            Retry
          </button>
        </div>
      </div>
    )
  }

  if (!isAuthenticated) {
    console.log("🔒 [SelectServer] User not authenticated, showing placeholder")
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
    console.log("⏳ [SelectServer] Loading state")
    return (
      <div className={styles.selectServer}>
        <h2 className={styles.title}>{t("selectServer")}</h2>
        <Dropdown
          title={t("loading") || "Loading..."}
          icon={<div>⏳</div>}
          content={[]}
          isIconLeft={true}
          selectedItem={{
            id: -2,
            title: t("loading") || "Loading...",
            icon: <div>⏳</div>,
          }}
          onSelect={() => {}}
          disabled={true}
        />
      </div>
    )
  }

  console.log("🎉 [SelectServer] Rendering servers dropdown:", {
    serversCount: servers.length,
    selectedServer,
    availableServers: servers.map(s => s.title),
  })

  return (
    <div className={styles.selectServer}>
      <h2 className={styles.title}>{t("selectServer")}</h2>
      <Dropdown
        title={selectedServer?.title || placeholderServer.title}
        icon={selectedServer?.icon || placeholderServer.icon}
        content={servers}
        isIconLeft={true}
        selectedItem={selectedServer || placeholderServer}
        onSelect={handleServerSelect}
        disabled={!isAuthenticated || servers.length === 0}
      />

      {/* Диагностическая информация (можно удалить после тестирования) */}
      <div style={{ fontSize: "12px", color: "#666", marginTop: "8px" }}>
        Loaded {servers.length} servers from server
      </div>
    </div>
  )
}

export default SelectServer
