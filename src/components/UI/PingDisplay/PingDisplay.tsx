// components/UI/PingDisplay/PingDisplay.tsx
import React from "react"
import styles from "./PingDisplay.module.scss"

interface PingDisplayProps {
  ping: number | null
  loading: boolean
  error: string | null
}

const PingDisplay: React.FC<PingDisplayProps> = ({ ping, loading, error }) => {
  // Фильтруем нереалистичные значения (меньше 1ms)
  const displayPing = ping && ping < 1 ? null : ping

  // Если есть пинг, показываем его даже во время загрузки (чтобы не было мигания)
  if (displayPing !== null) {
    // Определяем цвет в зависимости от значения пинга
    const getPingColor = (ping: number) => {
      if (ping < 110) return styles.pingGood
      if (ping < 150) return styles.pingMedium
      return styles.pingBad
    }

    return <div className={`${styles.ping} ${getPingColor(displayPing)}`}>{displayPing}ms</div>
  }

  if (loading) {
    return <div className={styles.pingLoading}>...</div>
  }

  if (error) {
    return <div className={styles.pingError}>--</div>
  }

  return <div className={styles.pingUnknown}>--</div>
}

export default PingDisplay
