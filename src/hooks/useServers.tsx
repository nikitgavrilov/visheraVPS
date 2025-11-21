// src/hooks/useServers.tsx
import React, { useMemo } from "react"
import { useAppSelector } from "../store/hooks"
import { useAvailableLocations } from "./tauri/useAvailableLocations"
import { useAuth } from "./tauri/useAuth"
import { IServer } from "../types/IServer"

// Импорты иконок
import FlagUSA from "../icons/flags/FlagUSA"
import FlagNetherlands from "../icons/flags/FlagNetherlands"
import FlagGermany from "../icons/flags/FlagGermany"
import FlagFinland from "../icons/flags/FlagFinland"
import FlagSerbia from "../icons/flags/FlagSerbia"
import FlagKorea from "../icons/flags/FlagKorea"
import FlagKazakhstan from "../icons/flags/FlagKazakhstan"
import FlagHK from "../icons/flags/FlagHK"
import FlagRomania from "../icons/flags/FlagRomania"
import FlagRussia from "../icons/flags/FlagRussia"

// Хелпер для иконок
const getFlagIcon = (locationName: string): React.ReactNode => {
  const name = locationName.toLowerCase()
  if (name.includes("usa") || name.includes("united states")) return <FlagUSA />
  if (name.includes("netherlands")) return <FlagNetherlands />
  if (name.includes("germany")) return <FlagGermany />
  if (name.includes("finland")) return <FlagFinland />
  if (name.includes("serbia")) return <FlagSerbia />
  if (name.includes("korea")) return <FlagKorea />
  if (name.includes("kazakhstan")) return <FlagKazakhstan />
  if (name.includes("hong kong")) return <FlagHK />
  if (name.includes("romania")) return <FlagRomania />
  if (name.includes("russia")) return <FlagRussia />
  return <div>🌐</div>
}

interface UseServersReturn {
  servers: IServer[]
  loading: boolean
  error: string | null
  isEmpty: boolean
  isUnauthorized: boolean
}

export const useServers = (): UseServersReturn => {
  // Исправлены пути импортов, теперь TypeScript корректно увидит типы возвращаемых данных
  const { locations, loading: locationsLoading, error: locationsError } = useAvailableLocations()
  const { user, isAuthenticated } = useAuth()

  // Получаем состояние только для чтения (если понадобится в будущем),
  // dispatch убрали так как он не использовался
  const _reduxSelectedId = useAppSelector(state => state.servers.selectedServerId)

  const servers = useMemo((): IServer[] => {
    if (!isAuthenticated || !user?.servers || locations.length === 0) {
      return []
    }

    // locations имеет тип [string, string][], поэтому типы name и key выводятся автоматически
    return locations
      .map(([name, key]) => {
        // URI берем из сессии пользователя
        const serverUri = user.servers[key] || ""

        return {
          id: key, // ID локации
          title: name, // Название
          icon: getFlagIcon(name),
          uri: serverUri,
        }
      })
      .filter((s: IServer) => !!s.uri) // Явно указываем тип аргумента фильтра
  }, [locations, user, isAuthenticated])

  const isEmpty = servers.length === 0 && !locationsLoading

  return {
    servers,
    loading: locationsLoading,
    error: locationsError,
    isEmpty,
    isUnauthorized: !isAuthenticated,
  }
}
