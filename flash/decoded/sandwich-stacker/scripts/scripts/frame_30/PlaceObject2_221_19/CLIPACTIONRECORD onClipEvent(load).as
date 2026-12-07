onClipEvent(load){
   stop();
   if(_parent.v.nbrLife > _parent.v.lifeChange)
   {
      var inverseScale = _parent.v.lifeScale - _parent.v.nbrLife + 1;
      bar._xscale = Math.floor(inverseScale / _parent.v.lifeScale * 100);
      this.gotoAndPlay("ding");
   }
   else
   {
      bar._xscale = 0;
      var inverseScale = _parent.v.lifeScale - _parent.v.nbrLife;
      bar._xscale = Math.floor(inverseScale / _parent.v.lifeScale * 100);
   }
   _parent.v.lifeChange = _parent.v.nbrLife;
}
