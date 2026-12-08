stop();
doPause();
scoreString = "";
view = clock.doView();
rate = Math.floor(mass / (clock.time / 60000) * 10) / 10;
flash._visible = false;
clock._visible = true;
