function onEnterFrame()
{
   if(this.hit.hitTest(_parent._parent.MAN.hit) && _parent._parent.manHitFloor < 2 && _parent._parent.flipSwitch == false)
   {
      touchTimer++;
      _parent._parent.xSpeed = 0;
      _parent._parent.ySpeed = 0;
      _parent._parent.MAN.sprite.gotoAndStop("win");
      _parent._parent.coiner = false;
   }
   if(touchTimer == 20)
   {
      _parent._parent.levelComplete++;
   }
}
var touchTimer = 0;
