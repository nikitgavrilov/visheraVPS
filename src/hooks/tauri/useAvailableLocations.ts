// src/hooks/tauri/useAvailableLocations.ts
import { useState, useEffect } from "react"
import { getAvailableLocations } from "../../config/tauri.commands.config"

// Указываем явный тип для состояния
export const useAvailableLocations = () => {
  const [locations, setLocations] = useState<[string, string][]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchLocations = async () => {
    try {
      setLoading(true)
      // Ожидаем массив кортежей [PrettyName, Key]
      const availableLocations = await getAvailableLocations()
      setLocations(availableLocations)
      setError(null)
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "Failed to fetch locations"
      console.error("❌ [useAvailableLocations] Error:", errorMessage)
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
