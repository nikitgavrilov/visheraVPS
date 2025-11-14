import React, { useMemo } from "react"
import FlagUSA from "../icons/flags/FlagUSA"
import FlagNetherlands from "../icons/flags/FlagNetherlands"
import FlagGermany from "../icons/flags/FlagGermany"
import FlagFinland from "../icons/flags/FlagFinland"
import FlagSerbia from "../icons/flags/FlagSerbia"
import FlagKorea from "../icons/flags/FlagKorea"
import FlagKazakhstan from "../icons/flags/FlagKazakhstan"
import FlagHK from "../icons/flags/FlagHK"

import { IServer } from "../types/IServer"
import { useAvailableLocations } from "./tauri/useAvailableLocations"
import { useAuth } from "./tauri/useAuth"
import FlagRomania from "../icons/flags/FlagRomania"

const locationIcons: Record<string, React.ReactNode> = {
  USA: <FlagUSA />,
  Netherlands: <FlagNetherlands />,
  Germany: <FlagGermany />,
  Finland: <FlagFinland />,
  Serbia: <FlagSerbia />,
  Korea: <FlagKorea />,
  Kazakhstan: <FlagKazakhstan />,
  "Hong Kong": <FlagHK />,
  Romania: <FlagRomania />,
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

    const serverList = locations
      .map((location: [string, string]): IServer => {
        const [locationName, locationId] = location
        const serverUri = user.servers[locationId]

        return {
          id: locationId,
          title: locationName,
          icon: locationIcons[locationName] || <div>🌐</div>,
          uri: serverUri || "",
        }
      })
      .filter((server: IServer) => server.uri && server.uri.startsWith("vless://"))

    console.log("🔄 [useServers] Processed servers:", {
      total: serverList.length,
      servers: serverList.map(s => ({ title: s.title, hasUri: !!s.uri })),
    })

    return serverList
  }, [locations, user, isAuthenticated])

  return {
    servers,
    loading: locationsLoading,
    error: locationsError,
    isEmpty: servers.length === 0 && !locationsLoading,
    isUnauthorized: !isAuthenticated,
  }
}
