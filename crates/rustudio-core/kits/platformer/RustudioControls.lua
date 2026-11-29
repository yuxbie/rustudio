-- rustudio built-in side-scrolling platformer controls and camera
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local RunService = game:GetService("RunService")

local player = Players.LocalPlayer
local camera = workspace.CurrentCamera

local distance = 28
local STICK_DEADZONE = 0.15
local stickX = 0

local function down(key)
	return UserInputService:IsKeyDown(key) and 1 or 0
end

UserInputService.InputChanged:Connect(function(input)
	if input.UserInputType == Enum.UserInputType.Gamepad1 and input.KeyCode == Enum.KeyCode.Thumbstick1 then
		stickX = math.abs(input.Position.X) < STICK_DEADZONE and 0 or input.Position.X
	end
end)

local function padJump()
	local ok, pressed = pcall(function()
		return UserInputService:IsGamepadButtonDown(Enum.UserInputType.Gamepad1, Enum.KeyCode.ButtonA)
	end)
	return ok and pressed
end

RunService.RenderStepped:Connect(function()
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local root = character and character:FindFirstChild("HumanoidRootPart")
	if not humanoid or not root then
		return
	end

	camera = workspace.CurrentCamera or camera
	camera.CameraType = Enum.CameraType.Scriptable

	local right = math.clamp(down(Enum.KeyCode.D) - down(Enum.KeyCode.A) + stickX, -1, 1)
	humanoid:Move(Vector3.new(right, 0, 0), false)
	humanoid.Jump = UserInputService:IsKeyDown(Enum.KeyCode.Space) or UserInputService:IsKeyDown(Enum.KeyCode.W) or padJump()

	local focus = root.Position + Vector3.new(0, 2, 0)
	camera.CFrame = CFrame.lookAt(focus + Vector3.new(0, 2, distance), focus)
end)
