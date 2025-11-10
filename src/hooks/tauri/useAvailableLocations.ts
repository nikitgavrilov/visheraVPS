// hooks/tauri/useAvailableLocations.ts
import { useState, useEffect } from "react"
import { getAvailableLocations } from "../../config/tauri.commands.config"

export const useAvailableLocations = () => {
  const [locations, setLocations] = useState<[string, string][]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchLocations = async () => {
    try {
      setLoading(true)
      console.log("🔄 [useAvailableLocations] Fetching locations from backend...")

      const availableLocations = await getAvailableLocations()
      console.log("✅ [useAvailableLocations] Backend response:", availableLocations)

      // Диагностика данных
      console.log("📊 [useAvailableLocations] Data analysis:", {
        totalLocations: availableLocations.length,
        locations: availableLocations.map(([name, locationId]) => ({
          name,
          locationId,
          locationIdLength: locationId.length,
        })),
      })

      setLocations(availableLocations)
      setError(null)
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "Failed to fetch locations"
      console.error("❌ [useAvailableLocations] Error:", errorMessage, err)
      setError(errorMessage)
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    fetchLocations()
  }, [])

  return { locations, loading, error, refetch: fetchLocations }
}