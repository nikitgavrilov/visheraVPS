import React from "react"
import styles from "./LoadingSpinner.module.scss"

interface LoadingSpinnerProps {
  width?: number
  height?: number
  className?: string
}

const LoadingSpinner: React.FC<LoadingSpinnerProps> = ({
  width = 20,
  height = 20,
  className = "",
}) => {
  return (
    <div
      style={{
        width,
        height,
      }}
      className={`${styles.loadingSpinner} ${className}`}
      aria-label="Loading"
      role="status"
    />
  )
}

export default LoadingSpinner
