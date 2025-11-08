import React from "react"
import styles from "./LoadingSpinner.module.scss"

interface LoadingSpinnerProps {
  width: number
  height: number
}

const LoadingSpinner: React.FC<LoadingSpinnerProps> = ({ width, height }) => {
  return (
    <div
      style={{
        width: width,
        height: height,
      }}
      className={styles.loadingSpinner}
    ></div>
  )
}

export default LoadingSpinner
