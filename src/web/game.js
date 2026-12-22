// The bill as a wall of 100 bricks (each about 1% of the cost), playable as a
// brick-breaker. Loaded before app.js, which calls billWall.setEstimate().
"use strict";

const billWall = (() => {
  // Everything is drawn in a fixed 240x150 space and scaled to the canvas
  const W = 240;
  const H = 150;
  const COLS = 20;
  const ROWS = 5;
  const BRICK_W = W / COLS;
  const BRICK_H = 8;
  const WALL_TOP = 12;
  const PADDLE_W = 34;
  const PADDLE_H = 4;
  const PADDLE_Y = H - 12;
  const PADDLE_SPEED = 210;
  const BALL = 4;
  const START_SPEED = 105;
  const LIVES = 3;
  const REVEAL_MS = 450;

  const canvas = document.getElementById("wall");
  const ctx = canvas.getContext("2d");
  const note = document.getElementById("game-note");
  const playButton = document.getElementById("game-play");
  const soundButton = document.getElementById("game-sound");
  const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

  const css = getComputedStyle(document.documentElement);
  const color = (name) => css.getPropertyValue(name).trim();
  const COLORS = {
    prompt: color("--prompt"),
    completion: color("--completion"),
    ink: "",
  };
  // The canvas inherits the text colour, which high-contrast mode replaces along with the background
  const forcedColors = matchMedia("(forced-colors: active)");
  const readInk = () => {
    COLORS.ink = getComputedStyle(canvas).color;
  };
  readInk();

  let formatMoney = String;
  let total = 0;
  let bricks = []; // { x, y, kind, alive }, filled column by column so the split reads left to right
  let playing = false;
  let paddleX = W / 2;
  let ball = null;
  let lives = LIVES;
  let waitUntil = 0; // the ball sits on the paddle until this time
  let lastFrame = 0;
  let frame = 0;
  let revealFrame = 0;
  let shownColumns = COLS;
  const keys = { left: false, right: false };

  // Sound: short square-wave blips, off until the player asks for them
  let audio = null;
  let soundOn = false;

  function blip(frequency, seconds = 0.06) {
    if (!soundOn || !audio) return;
    const oscillator = audio.createOscillator();
    const gain = audio.createGain();
    const now = audio.currentTime;
    oscillator.type = "square";
    oscillator.frequency.value = frequency;
    gain.gain.setValueAtTime(0.05, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + seconds);
    oscillator.connect(gain).connect(audio.destination);
    oscillator.start(now);
    oscillator.stop(now + seconds);
  }

  function draw() {
    const scale = canvas.width / W;
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, W, H);

    for (const brick of bricks) {
      if (!brick.alive || brick.x / BRICK_W >= shownColumns) continue;
      ctx.fillStyle = COLORS[brick.kind];
      ctx.globalAlpha = 0.45;
      ctx.fillRect(brick.x + 0.5, brick.y + 0.5, BRICK_W - 1, BRICK_H - 1);
      ctx.globalAlpha = 1;
      ctx.strokeStyle = COLORS[brick.kind];
      ctx.lineWidth = 1;
      ctx.strokeRect(brick.x + 1, brick.y + 1, BRICK_W - 2, BRICK_H - 2);
    }

    ctx.fillStyle = COLORS.ink;
    ctx.shadowColor = COLORS.completion;
    ctx.shadowBlur = 6 * scale;
    ctx.fillRect(paddleX - PADDLE_W / 2, PADDLE_Y, PADDLE_W, PADDLE_H);
    const x = ball ? ball.x : paddleX;
    const y = ball ? ball.y : PADDLE_Y - BALL / 2;
    ctx.shadowColor = COLORS.prompt;
    ctx.fillRect(x - BALL / 2, y - BALL / 2, BALL, BALL);
    ctx.shadowBlur = 0;
  }

  function resize() {
    const wanted = Math.max(1, Math.round((canvas.clientWidth * devicePixelRatio) / W));
    if (canvas.width !== W * wanted) {
      canvas.width = W * wanted;
      canvas.height = H * wanted;
    }
    draw();
  }

  function buildWall(promptCost) {
    // A side that costs something always gets at least one brick
    let promptBricks = total > 0 ? Math.round((promptCost / total) * 100) : 0;
    if (promptCost > 0) promptBricks = Math.max(1, promptBricks);
    if (promptCost < total) promptBricks = Math.min(99, promptBricks);

    bricks = [];
    if (total <= 0) return;
    for (let i = 0; i < COLS * ROWS; i++) {
      bricks.push({
        x: Math.floor(i / ROWS) * BRICK_W,
        y: WALL_TOP + (i % ROWS) * BRICK_H,
        kind: i < promptBricks ? "prompt" : "completion",
        alive: true,
      });
    }
  }

  function reveal() {
    cancelAnimationFrame(revealFrame);
    if (reducedMotion.matches) {
      shownColumns = COLS;
      draw();
      return;
    }
    const start = performance.now();
    const step = (now) => {
      const progress = Math.min(1, Math.max(0, now - start) / REVEAL_MS);
      shownColumns = Math.ceil(progress * COLS);
      draw();
      if (progress < 1) revealFrame = requestAnimationFrame(step);
    };
    revealFrame = requestAnimationFrame(step);
  }

  const cleared = () => bricks.filter((brick) => !brick.alive).length;
  const knockedOff = () => formatMoney((total * cleared()) / bricks.length);

  function showIdleNote() {
    note.textContent = total > 0 ? "Each brick is about 1% of the bill." : "Nothing to pay, so there is no wall to break.";
  }

  function showScore() {
    note.textContent = `Knocked off ${knockedOff()} of ${formatMoney(total)}. Balls left: ${lives}.`;
  }

  function resetBall(now) {
    ball = null;
    waitUntil = now + 900;
  }

  function launch() {
    const angle = (Math.random() - 0.5) * 0.9;
    ball = { x: paddleX, y: PADDLE_Y - BALL / 2 - 0.1, vx: Math.sin(angle), vy: -Math.cos(angle) };
  }

  function finish(message) {
    playing = false;
    cancelAnimationFrame(frame);
    canvas.classList.remove("is-playing");
    playButton.textContent = "Play again";
    note.textContent = message;
    draw();
  }

  function moveBall(distance) {
    const half = BALL / 2;
    const previousX = ball.x;
    ball.x += ball.vx * distance;
    ball.y += ball.vy * distance;

    if (ball.x < half || ball.x > W - half) {
      ball.x = Math.min(W - half, Math.max(half, ball.x));
      ball.vx = -ball.vx;
      blip(180);
    }
    if (ball.y < half) {
      ball.y = half;
      ball.vy = Math.abs(ball.vy);
      blip(180);
    }

    const onPaddle = Math.abs(ball.x - paddleX) <= PADDLE_W / 2 + half;
    if (ball.vy > 0 && onPaddle && ball.y + half >= PADDLE_Y && ball.y - half <= PADDLE_Y + PADDLE_H) {
      // Where it lands on the paddle sets the angle, up to 60 degrees
      const angle = Math.max(-1, Math.min(1, (ball.x - paddleX) / (PADDLE_W / 2))) * (Math.PI / 3);
      ball.vx = Math.sin(angle);
      ball.vy = -Math.cos(angle);
      ball.y = PADDLE_Y - half;
      blip(260);
      return;
    }

    const hit = bricks.find(
      (brick) =>
        brick.alive &&
        ball.x + half > brick.x &&
        ball.x - half < brick.x + BRICK_W &&
        ball.y + half > brick.y &&
        ball.y - half < brick.y + BRICK_H
    );
    if (hit) {
      hit.alive = false;
      const cameFromSide = previousX + half <= hit.x || previousX - half >= hit.x + BRICK_W;
      if (cameFromSide) ball.vx = -ball.vx;
      else ball.vy = -ball.vy;
      blip(hit.kind === "prompt" ? 520 : 660);
      showScore();
    }
  }

  function tick(now) {
    if (!playing) return;
    const seconds = Math.min(0.033, Math.max(0, now - lastFrame) / 1000);
    lastFrame = now;

    const direction = Number(keys.right) - Number(keys.left);
    movePaddle(paddleX + direction * PADDLE_SPEED * seconds);

    if (!ball && now >= waitUntil) launch();
    if (ball) {
      const distance = (START_SPEED + cleared() * 0.7) * seconds;
      const steps = Math.ceil(distance / 1.5);
      for (let i = 0; i < steps; i++) moveBall(distance / steps);

      if (cleared() === bricks.length) {
        blip(880, 0.4);
        finish(`Wall cleared! Sadly, the bill is still ${formatMoney(total)}.`);
        return;
      }
      if (ball.y > H + BALL) {
        lives -= 1;
        blip(90, 0.3);
        if (lives === 0) {
          ball = null;
          finish(`Game over. You knocked off ${knockedOff()}, but the bill is still ${formatMoney(total)}.`);
          return;
        }
        resetBall(now);
        showScore();
      }
    }
    draw();
    frame = requestAnimationFrame(tick);
  }

  function movePaddle(x) {
    paddleX = Math.min(W - PADDLE_W / 2, Math.max(PADDLE_W / 2, x));
  }

  function rebuild() {
    for (const brick of bricks) brick.alive = true;
    ball = null;
    paddleX = W / 2;
  }

  function start() {
    cancelAnimationFrame(revealFrame);
    shownColumns = COLS;
    rebuild();
    lives = LIVES;
    keys.left = keys.right = false;
    playing = true;
    canvas.classList.add("is-playing");
    playButton.textContent = "Stop game";
    lastFrame = performance.now();
    resetBall(lastFrame);
    note.textContent = "Move with the mouse, a finger or the arrow keys.";
    frame = requestAnimationFrame(tick);
  }

  function stop() {
    playing = false;
    cancelAnimationFrame(frame);
    canvas.classList.remove("is-playing");
    rebuild();
    playButton.textContent = "Play your bill";
    showIdleNote();
    draw();
  }

  function setEstimate(totalCost, promptCost, format) {
    total = totalCost;
    formatMoney = format;
    buildWall(promptCost);
    stop();
    playButton.disabled = total <= 0;
    const share = total > 0 ? Math.round((promptCost / total) * 100) : 0;
    canvas.setAttribute(
      "aria-label",
      total > 0 ? `Cost split: ${share}% prompt tokens, ${100 - share}% completion tokens` : "Cost split: nothing to pay"
    );
    reveal();
  }

  playButton.addEventListener("click", () => (playing ? stop() : start()));

  soundButton.addEventListener("click", () => {
    soundOn = !soundOn;
    if (soundOn) {
      audio = audio || new AudioContext();
      audio.resume();
      blip(660);
    }
    soundButton.textContent = soundOn ? "Sound on" : "Sound off";
  });

  function followPointer(event) {
    if (!playing) return;
    const box = canvas.getBoundingClientRect();
    movePaddle(((event.clientX - box.left) / box.width) * W);
  }
  canvas.addEventListener("pointerdown", followPointer);
  canvas.addEventListener("pointermove", followPointer);

  function onKey(event) {
    if (!playing) return;
    const pressed = event.type === "keydown";
    // Arrow keys keep their normal job while a form field has focus
    if (pressed && event.target.closest("input, select")) return;
    if (event.key === "ArrowLeft") keys.left = pressed;
    else if (event.key === "ArrowRight") keys.right = pressed;
    else if (event.key === "Escape" && pressed) stop();
    else return;
    event.preventDefault();
  }
  document.addEventListener("keydown", onKey);
  document.addEventListener("keyup", onKey);
  window.addEventListener("blur", () => {
    keys.left = keys.right = false;
  });

  forcedColors.addEventListener("change", () => {
    readInk();
    draw();
  });

  new ResizeObserver(resize).observe(canvas);
  resize();

  return { setEstimate };
})();
