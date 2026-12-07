onClipEvent(load){
   xspeed = 0;
   yspeed = random(50) / 40;
   startx = _parent.yeti._x;
   starty = _Y;
   act = "fall";
   aktiv = false;
   this.swapDepths(1000);
   _parent.schlagx = _parent.yeti._x;
}
