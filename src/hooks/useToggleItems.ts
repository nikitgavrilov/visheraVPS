import { useState } from "react"
import { IToggleItem } from "../types/IToggleItem"

const useToggleItems = (initialItems: Omit<IToggleItem, "isEnabled">[], storageKey?: string) => {
  const [items, setItems] = useState<IToggleItem[]>(() => {
    if (storageKey) {
      const saved = localStorage.getItem(storageKey)
      if (saved) {
        try {
          const savedStates: { id: string | number; isEnabled: boolean }[] = JSON.parse(saved)
          const savedMap = new Map(savedStates.map(s => [s.id, s.isEnabled]))
          return initialItems.map(item => ({
            ...item,
            isEnabled: savedMap.has(item.id) ? savedMap.get(item.id)! : false,
          }))
        } catch (e) {
          console.warn(`Failed to parse saved items for key "${storageKey}", using defaults`, e)
        }
      }
    }
    return initialItems.map(item => ({ ...item, isEnabled: false }))
  })

  const toggleItem = (id: string | number, isEnabled: boolean) => {
    setItems(prev => prev.map(item => (item.id === id ? { ...item, isEnabled } : item)))
  }

  // Сохранение в localStorage при изменении состояния items
  if (storageKey) {
    const serializable = items.map(({ id, isEnabled }) => ({ id, isEnabled }))
    try {
      localStorage.setItem(storageKey, JSON.stringify(serializable))
    } catch (e) {
      console.warn(`Failed to save items to localStorage for key "${storageKey}"`, e)
    }
  }

  return [items, toggleItem] as const // Используем 'const' для корректного вывода типов
}

export default useToggleItems
