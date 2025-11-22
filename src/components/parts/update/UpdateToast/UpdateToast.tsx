import { forwardRef, useCallback } from "react"
import { useSnackbar, SnackbarContent, CustomContentProps, SnackbarKey } from "notistack"
import styles from "./UpdateToast.module.scss"

// Изменение здесь: используем Partial для CustomContentProps,
// чтобы служебные пропсы notistack стали необязательными
interface UpdateToastProps extends Partial<CustomContentProps> {
  id: SnackbarKey // id обязателен для закрытия
  version: string
  onUpdate: () => void
  onDismiss: () => void
}

const UpdateToast = forwardRef<HTMLDivElement, UpdateToastProps>(
  ({ id, style, version, onUpdate, onDismiss }, ref) => {
    const { closeSnackbar } = useSnackbar()

    const handleDismiss = useCallback(() => {
      closeSnackbar(id)
      onDismiss()
    }, [id, closeSnackbar, onDismiss])

    const handleUpdate = useCallback(() => {
      closeSnackbar(id)
      onUpdate()
    }, [id, closeSnackbar, onUpdate])

    return (
      <SnackbarContent ref={ref} style={style}>
        <div className={styles.container}>
          <div className={styles.header}>
            <span style={{ fontSize: "20px" }}>🚀</span>
            <h4>Update Available</h4>
          </div>
          <p className={styles.version}>New version {version} is ready to install.</p>
          
          <div className={styles.actions}>
            <button 
              className={`${styles.button} ${styles.dismiss}`} 
              onClick={handleDismiss}
            >
              Skip
            </button>
            <button 
              className={`${styles.button} ${styles.confirm}`} 
              onClick={handleUpdate}
            >
              Update
            </button>
          </div>
        </div>
      </SnackbarContent>
    )
  }
)

export default UpdateToast