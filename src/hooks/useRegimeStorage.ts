// hooks/useRegimeStorage.ts
import { useCallback } from "react"
import { Regime } from "../types/IRegime"
import useLocalStorageState from "./useLocalStorage"

const REGIME_STORAGE_KEY = "current-regime"

export const useRegimeStorage = () => {
  const [currentRegime, setCurrentRegime] = useLocalStorageState<Regime>(
    REGIME_STORAGE_KEY,
    "global"
  )

  const handleRegimeChange = useCallback(
    (regime: Regime) => {
      setCurrentRegime(regime)
      console.log("💾 Regime changed to:", regime)
    },
    [setCurrentRegime]
  )

  return {
    currentRegime,
    handleRegimeChange,
  }
}
