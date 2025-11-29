// src/hooks/useServers.tsx
import React, { useMemo } from "react"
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
import FlagJapan from "../icons/flags/FlagJapan"

// Порядок сортировки серверов
const SERVER_PRIORITY = ["Germany", "Finland", "Romania", "Japan", "Korea", "USA"]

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
  if (name.includes("japan")) return <FlagJapan />
  return <div>🌐</div>
}

// Хелпер для исправления названий (Usa -> USA, Hk -> HK и т.д.)
const formatTitle = (name: string): string => {
  if (name === "Usa") return "USA"
  if (name === "Hk") return "HK"
  if (name === "Uae") return "UAE"
  return name
}

interface UseServersReturn {
  servers: IServer[]
  loading: boolean
  error: string | null
  isEmpty: boolean
  isUnauthorized: boolean
}

export const useServers = (): UseServersReturn => {
  const { locations, loading: locationsLoading, error: locationsError } = useAvailableLocations()
  const { user, isAuthenticated } = useAuth()

  const servers = useMemo((): IServer[] => {
    if (!isAuthenticated || !user?.servers || locations.length === 0) {
      return []
    }

    return locations
      .map(([name, key]) => {
        // URI берем из сессии пользователя
        const serverUri = user.servers[key] || ""

        // Применяем форматирование названия
        const displayTitle = formatTitle(name)

        return {
          id: key, // ID локации
          title: displayTitle, // Отформатированное название
          icon: getFlagIcon(name),
          uri: serverUri,
        }
      })
      .filter((s: IServer) => !!s.uri)
      .sort((a, b) => {
        const indexA = SERVER_PRIORITY.indexOf(a.title)
        const indexB = SERVER_PRIORITY.indexOf(b.title)

        // Если оба элемента есть в списке приоритетов, сортируем по индексу
        if (indexA !== -1 && indexB !== -1) {
          return indexA - indexB
        }

        // Если только A есть в списке, он идет раньше
        if (indexA !== -1) return -1

        // Если только B есть в списке, он идет раньше
        if (indexB !== -1) return 1

        // Если обоих нет в списке, сортируем по алфавиту
        return a.title.localeCompare(b.title)
      })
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
