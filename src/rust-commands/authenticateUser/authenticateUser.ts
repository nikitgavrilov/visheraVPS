// import { invoke } from "@tauri-apps/api/tauri"

// interface UserSession {
//   user_id: string
//   user_key: string
//   subscription_valid_until: string
//   servers: {
//     usa: string
//     netherlands: string
//     germany: string
//     finland: string
//     serbia: string
//     korea: string
//     kazakhstan: string
//     hongkong: string
//   }
//   authenticated_at: string
// }

// interface CommandResponse<T> {
//   success: boolean
//   data?: T
//   error?: string
// }

// export const authenticateUser = async (userKey: string): Promise<UserSession> => {
//   try {
//     const response: CommandResponse<UserSession> = await invoke("authenticate_user", {
//       userKey,
//     })

//     if (response.success && response.data) {
//       return response.data
//     } else {
//       throw new Error(response.error || "Authentication failed")
//     }
//   } catch (error) {
//     console.error("Authentication error:", error)
//     throw error
//   }
// }
