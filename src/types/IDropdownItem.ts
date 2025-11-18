// types/IDropdownItem.ts
import { IServer } from "./IServer"
import { ISelectableItem } from "./ISelectableItem"

export type IDropdownItem = IServer | ISelectableItem

// Type guard для проверки IServer
export const isServer = (item: IDropdownItem): item is IServer => {
  return (item as IServer).uri !== undefined
}
