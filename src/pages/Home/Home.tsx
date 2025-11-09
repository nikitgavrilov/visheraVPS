// Home.tsx
import React, { useState, useEffect } from "react"
import styles from "./Home.module.scss"
import Top from "../../components/parts/home/Top/Top"
import Info from "../../components/parts/home/Info/Info"
import SelectServer from "../../components/parts/home/SelectServer/SelectServer"
import PowerButton from "../../components/parts/home/PowerButton/PowerButton"
import Regimes from "../../components/parts/home/Regimes/Regimes"
import { IServer } from "../../types/IServer"
import { useConnection } from "../../hooks/tauri/useConnection"
import { useAppStatus } from "../../hooks/tauri/useAppStatus"
import { useCustomRule } from "../../hooks/tauri/useCustomRule"
import { Regime } from "../../types/IRegime"
import useLocalStorageState from "../../hooks/useLocalStorage"

// Ключ для хранения режима в localStorage
const REGIME_STORAGE_KEY = "current-regime"

const Home: React.FC = () => {
  const [selectedServer, setSelectedServer] = useState<IServer | null>(null)
  const [currentRegime, setCurrentRegime] = useLocalStorageState<Regime>(
    REGIME_STORAGE_KEY,
    "global"
  )
  const [validationError, setValidationError] = useState<string | null>(null)

  const { connect, disconnect, connecting, disconnecting, connectionError } = useConnection()
  const { status, loading: statusLoading } = useAppStatus()
  const {
    generateCustomRuleConfig,
    isCustomModeActive,
    generating: generatingCustomRule,
  } = useCustomRule()

  // Загружаем сохраненный режим при монтировании
  useEffect(() => {
    const savedRegime = localStorage.getItem(REGIME_STORAGE_KEY) as Regime | null
    if (savedRegime && (savedRegime === "rule" || savedRegime === "global")) {
      setCurrentRegime(savedRegime)
      console.log("📂 Loaded regime from storage:", savedRegime)
    }
  }, [])

  // Сохраняем режим при изменении
  const handleRegimeChange = (regime: Regime) => {
    setCurrentRegime(regime)
    localStorage.setItem(REGIME_STORAGE_KEY, regime)
    console.log("💾 Saved regime to storage:", regime)
  }

  // Определяем фактический режим для подключения
  const getActualMode = (): "rule" | "global" | "custom" => {
    if (currentRegime === "rule" && isCustomModeActive()) {
      return "custom"
    }
    return currentRegime
  }

  // Валидация данных перед подключением
  const validateConnectionParams = (): boolean => {
    if (!selectedServer) {
      setValidationError("No server selected")
      return false
    }

    if (!selectedServer.uri) {
      setValidationError("Selected server has no URI")
      return false
    }

    if (!currentRegime) {
      setValidationError("No regime selected")
      return false
    }

    // Для custom режима проверяем, что конфигурация активна
    if (getActualMode() === "custom" && !isCustomModeActive()) {
      setValidationError("Custom rule configuration is not active")
      return false
    }

    setValidationError(null)
    return true
  }

  // Функция для обработки подключения/отключения
  const handlePowerToggle = async () => {
    if (status?.connected) {
      // Если подключены - отключаемся
      console.log("🔌 Disconnecting...")
      await disconnect()
    } else {
      // Если отключены - подключаемся
      console.log("🔗 Attempting to connect...")

      if (!validateConnectionParams()) {
        console.error("❌ Connection validation failed:", validationError)
        return
      }

      const actualMode = getActualMode()
      console.log("✅ Connection params validated:", {
        server: selectedServer?.title,
        uri: selectedServer?.uri ? `${selectedServer.uri.substring(0, 50)}...` : "empty",
        regime: currentRegime,
        actualMode: actualMode,
      })

      try {
        // Для custom режима сначала генерируем конфигурацию
        if (actualMode === "custom") {
          console.log("🔄 Generating custom rule configuration before connect...")
          await generateCustomRuleConfig()
        }

        // Подключаемся с фактическим режимом
        await connect(selectedServer!.uri, actualMode)
      } catch (error) {
        console.error("❌ Connection failed:", error)
      }
    }
  }

  // Очищаем ошибки при изменении параметров
  useEffect(() => {
    setValidationError(null)
  }, [selectedServer, currentRegime])

  // Определяем состояние кнопки
  const isConnecting = connecting || disconnecting || generatingCustomRule
  const isDisabled = !selectedServer || statusLoading || !!validationError

  return (
    <main className={styles.main}>
      <Top />
      <Info />
      <SelectServer
        selectedServer={selectedServer}
        onServerSelect={setSelectedServer}
      />
      <PowerButton
        isConnected={status?.connected || false}
        isConnecting={isConnecting}
        onPowerToggle={handlePowerToggle}
        disabled={isDisabled}
      />
      <Regimes
        currentRegime={currentRegime}
        onRegimeChange={handleRegimeChange}
      />

      {/* Отображение ошибок */}
      {validationError && (
        <div className={styles.validationError}>Configuration error: {validationError}</div>
      )}

      {connectionError && (
        <div className={styles.connectionError}>Connection error: {connectionError}</div>
      )}

      {/* Индикатор custom режима */}
      {currentRegime === "rule" && isCustomModeActive() && (
        <div className={styles.customModeIndicator}>🛠️ Custom Rule Mode Active</div>
      )}

      {/* Диагностическая информация */}
      <div className={styles.debugInfo}>
        <div>Selected Server: {selectedServer?.title || "None"}</div>
        <div>Current Regime: {currentRegime}</div>
        <div>Actual Mode: {getActualMode()}</div>
        <div>Custom Mode Active: {isCustomModeActive() ? "Yes" : "No"}</div>
        <div>Connection Status: {status?.connected ? "Connected" : "Disconnected"}</div>
        {generatingCustomRule && <div>🔄 Generating Custom Rules...</div>}
      </div>
    </main>
  )
}

export default Home
