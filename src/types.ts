export type BleStatus = "scanning" | "connected" | "disconnected";

export interface ProfileSummary {
  id: string;
  name: string;
}

export interface BleSnapshot {
  status: BleStatus;
  countdown: number | null;
}

export type ButtonEvent =
  | { type: "press"; button: string; key: string | null }
  | { type: "release" };

export type LogEntry =
  | {
      kind: "button";
      id: number;
      time: string;
      button: string;
      key: string | null;
      pressedAt: number;
      releasedAt: number | null;
    }
  | {
      kind: "system";
      id: number;
      time: string;
      message: string;
    };
