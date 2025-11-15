// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Import the Command module from Tokio's process library for async command execution
use tokio::process::Command;

// This is the function that will be callable from JavaScript.
// The `#[tauri::command]` attribute makes it accessible to the frontend.
#[tauri::command]
async fn execute_local_command(command: String) -> Result<String, String> {
    // On Windows, we use `cmd.exe /C` to execute commands.
    // `cfg` is a compile-time flag that checks the target operating system.
    let (shell, flag) = if cfg!(target_os = "windows") {
        ("cmd", "/C")
    } else {
        ("sh", "-c") // On macOS and Linux, we use `sh -c`
    };
    
    // Use Tokio's async Command to avoid blocking the main thread.
    let output = Command::new(shell)
        .arg(flag)
        .arg(&command) // Pass the user's command as an argument to the shell
        .output()
        .await
        .map_err(|e| e.to_string())?; // Convert potential spawn errors to a String

    // Check if the command executed successfully.
    if output.status.success() {
        // If successful, convert the standard output (stdout) bytes to a String.
        // `from_utf8_lossy` is used to prevent crashes if the output is not valid UTF-8.
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        Ok(stdout)
    } else {
        // If the command fails, combine stdout and stderr to give a complete picture of the error.
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(format!(
            "Command failed with exit code: {}\n--- STDOUT ---\n{}\n--- STDERR ---\n{}",
            output.status, stdout, stderr
        ))
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![execute_local_command])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
