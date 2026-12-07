onClipEvent(enterFrame){
   _root.prevAng = _rotation;
   if(Key.isDown(38) && _rotation > -60 && !shoot && _parent.active && _root.active)
   {
      _rotation = _rotation - rsp;
      splaying = true;
   }
   else if(Key.isDown(40) && _rotation < -10 && !shoot && _parent.active && _root.active)
   {
      _rotation = _rotation + rsp;
      splaying = true;
   }
   else
   {
      _parent.soundloop.stop();
      splaying = false;
   }
   if(splaying)
   {
      if(!splaying2)
      {
         _parent.soundloop.play();
         splaying2 = true;
      }
   }
   else
   {
      splaying2 = false;
      _parent.soundloop.stop();
   }
   if(Key.isDown(32) && !shoot && _parent.active && _root.active)
   {
      play();
      _root.kittenLaunch(_root.point,_rotation,_root.power);
      shoot = true;
   }
   _parent.rot = - _rotation;
   if(Math.round(_parent.rot) == _parent.rot)
   {
      _parent.rot += ".0";
   }
}
