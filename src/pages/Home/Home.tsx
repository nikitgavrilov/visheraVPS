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
  const { status, loading: statusLoading, refetch: refetchStatus } = useAppStatus()
  const {
    generateCustomRuleConfig,
    isCustomModeActive,
    generating: generatingCustomRule,
  } = useCustomRule()

  // Загружаем сохраненный режим при монтировании
  useEffect(() => {
    const savedRegime = localStorage.getItem(REGIME_STORAGE_KEY) as Regime | null
    if (savedRegime && (savedRegime === "rule" || savedRegime === "global" || savedRegime === "custom")) {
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
    return currentRegime as "rule" | "global" | "custom"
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

    // Проверяем формат URI
    if (!selectedServer.uri.startsWith("vless://")) {
      setValidationError("Invalid server URI format. Must start with 'vless://'")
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
      try {
        const result = await disconnect()
        console.log("✅ Disconnect completed:", result)
        // Обновляем статус после отключения
        await refetchStatus()
      } catch (error) {
        console.error("❌ Disconnect failed:", error)
        // Даже при ошибке обновляем статус
        await refetchStatus()
      }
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
        const result = await connect(selectedServer!.uri, actualMode)
        console.log("✅ Connect completed:", result)
        // Обновляем статус после подключения
        await refetchStatus()
      } catch (error) {
        console.error("❌ Connection failed:", error)
        // Обновляем статус даже при ошибке
        await refetchStatus()
      }
    }
  }

  // Очищаем ошибки при изменении параметров
  useEffect(() => {
    setValidationError(null)
  }, [selectedServer, currentRegime])

  // Логируем ошибки подключения
  useEffect(() => {
    if (connectionError) {
      console.error("🔴 Connection error:", connectionError)
    }
  }, [connectionError])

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
        <div style={{ color: 'red', textAlign: 'center', marginTop: '10px' }}>
          ⚠️ {validationError}
        </div>
      )}
      {connectionError && (
        <div style={{ color: 'red', textAlign: 'center', marginTop: '10px' }}>
          🔴 Connection Error: {connectionError}
        </div>
      )}
    </main>
  )
}

export default Home