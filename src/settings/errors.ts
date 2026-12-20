import { ZodError, type core } from "zod";

const RANGE_MESSAGE: Record<string, string> = {
  workMinutes: "Work must be between 1 and 180 minutes.",
  breakMinutes: "Break must be between 1 and 180 minutes.",
  snoozeMinutes: "Snooze appearances must be between 5 and 480 minutes.",
  randomIntervalMinMinutes: "Interval minimum must be between 1 and 180 minutes.",
  randomIntervalMaxMinutes: "Interval maximum must be between 1 and 180 minutes.",
  randomDailyCap: "Daily cap must be between 1 and 24.",
  randomCooldownMinutes: "Send away cooldown must be between 1 and 480 minutes.",
  randomActiveStartMinutes: "Active hours start must be a time.",
  randomActiveEndMinutes: "Active hours end must be a time.",
};

const WHOLE_NUMBER_MESSAGE: Record<string, string> = {
  workMinutes: "Work must be a whole number of minutes.",
  breakMinutes: "Break must be a whole number of minutes.",
  snoozeMinutes: "Snooze appearances must be a whole number of minutes.",
  randomIntervalMinMinutes: "Interval minimum must be a whole number of minutes.",
  randomIntervalMaxMinutes: "Interval maximum must be a whole number of minutes.",
  randomDailyCap: "Daily cap must be a whole number.",
  randomCooldownMinutes: "Send away cooldown must be a whole number of minutes.",
};

export function messageOf(error: unknown) {
  if (error instanceof ZodError) {
    const lines = error.issues.map(formatIssue);
    return lines.length > 0 ? lines.join("\n") : "Check the values and try again.";
  }
  if (error instanceof Error) {
    return error.message;
  }
  if (error && typeof error === "object" && "message" in error) {
    return String(error.message);
  }
  return String(error);
}

function formatIssue(issue: core.$ZodIssue) {
  const field = issue.path.find((part) => typeof part === "string");
  const key = typeof field === "string" ? field : "";
  if (issue.code === "too_small" || issue.code === "too_big") {
    return RANGE_MESSAGE[key] ?? issue.message;
  }
  if (issue.code === "invalid_type" || issue.code === "not_multiple_of") {
    return WHOLE_NUMBER_MESSAGE[key] ?? RANGE_MESSAGE[key] ?? issue.message;
  }
  return RANGE_MESSAGE[key] ?? issue.message;
}
