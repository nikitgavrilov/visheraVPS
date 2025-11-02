import { IToggleItem } from "../types/IToggleItem"

const PROCESSES_STORAGE_KEY = "custom-rule-processes"

export const loadProcessesFromStorage = (): IToggleItem[] | null => {
  try {
    const data = localStorage.getItem(PROCESSES_STORAGE_KEY)
    return data ? JSON.parse(data) : null
  } catch (e) {
    console.warn("Failed to load processes from localStorage", e)
    return null
  }
}

export const saveProcessesToStorage = (processes: IToggleItem[]): void => {
  try {
    localStorage.setItem(PROCESSES_STORAGE_KEY, JSON.stringify(processes))
  } catch (e) {
    console.warn("Failed to save processes to localStorage", e)
  }
}
