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

// Исправляем тип - используем "rule" вместо "rules"
type Regime = "rule" | "global"

const Home: React.FC = () => {
  const [selectedServer, setSelectedServer] = useState<IServer | null>(null)
  const [currentRegime, setCurrentRegime] = useState<Regime>("global")
  const [validationError, setValidationError] = useState<string | null>(null)

  const { connect, disconnect, connecting, disconnecting, connectionError } = useConnection()
  const { status, loading: statusLoading } = useAppStatus()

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

      console.log("✅ Connection params validated:", {
        server: selectedServer?.title,
        uri: selectedServer?.uri ? `${selectedServer.uri.substring(0, 50)}...` : "empty",
        regime: currentRegime,
      })

      try {
        await connect(selectedServer!.uri, currentRegime)
      } catch (error) {
        console.error("❌ Connection failed:", error)
        // Ошибка уже обработана в useConnection
      }
    }
  }

  // Очищаем ошибки при изменении параметров
  useEffect(() => {
    setValidationError(null)
  }, [selectedServer, currentRegime])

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
        isConnecting={connecting || disconnecting}
        onPowerToggle={handlePowerToggle}
        disabled={!selectedServer || statusLoading || !!validationError}
      />
      <Regimes
        currentRegime={currentRegime}
        onRegimeChange={setCurrentRegime}
      />

      {/* Отображение ошибок */}
      {validationError && (
        <div className={styles.validationError}>Configuration error: {validationError}</div>
      )}

      {connectionError && (
        <div className={styles.connectionError}>Connection error: {connectionError}</div>
      )}

      {/* Диагностическая информация */}
      <div className={styles.debugInfo}>
        <div>Selected Server: {selectedServer?.title || "None"}</div>
        <div>Server URI: {selectedServer?.uri ? "✓ Present" : "✗ Missing"}</div>
        <div>Current Regime: {currentRegime}</div>
        <div>Connection Status: {status?.connected ? "Connected" : "Disconnected"}</div>
      </div>
    </main>
  )
}

export default Home
