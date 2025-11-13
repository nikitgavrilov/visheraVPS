import React from "react"
import styles from "./Home.module.scss"
import Top from "../../components/parts/home/Top/Top"
import Info from "../../components/parts/home/Info/Info"
import SelectServer from "../../components/parts/home/SelectServer/SelectServer"
import PowerButton from "../../components/parts/home/PowerButton/PowerButton"
import Regimes from "../../components/parts/home/Regimes/Regimes"
import { useRegimeStorage } from "../../hooks/useRegimeStorage"
import { useHomeConnection } from "../../hooks/tauri/useHomeConnection"
import { useServers } from "../../hooks/useServers"

const Home: React.FC = () => {
  const { currentRegime, handleRegimeChange } = useRegimeStorage()

  const {
    selectedServer,
    setSelectedServer,
    validationError,
    connectionError,
    isConnecting,
    isDisabled,
    handlePowerToggle,
    status,
    isReconnecting,
  } = useHomeConnection(currentRegime)

  const { servers, loading: serversLoading, isEmpty, isUnauthorized } = useServers()

  const errorMessage = validationError || connectionError
  const errorType = validationError ? "validation" : "connection"

  return (
    <main className={styles.main}>
      <Top />
      <Info />
      <SelectServer
        selectedServer={selectedServer}
        onServerSelect={setSelectedServer}
        servers={servers}
        loading={serversLoading}
        isEmpty={isEmpty}
        isUnauthorized={isUnauthorized}
        disabled={isConnecting} // Добавлено свойство disabled
      />
      <PowerButton
        isConnected={status?.connected || false}
        isConnecting={isConnecting}
        onPowerToggle={handlePowerToggle}
        disabled={isDisabled}
        isReconnecting={isReconnecting}
      />
      <Regimes
        currentRegime={currentRegime}
        onRegimeChange={handleRegimeChange}
        disabled={isConnecting} // Добавлено свойство disabled
      />

      {errorMessage && (
        <div className={`${styles.error} ${styles[errorType]}`}>
          {errorType === "validation" ? "⚠️" : "🔴"} {errorMessage}
        </div>
      )}
    </main>
  )
}

export default Home
