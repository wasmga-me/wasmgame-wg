onClipEvent(enterFrame){
   if(_parent.v.nbrLife != _parent.v.lifeChange and _parent.v.nbrLife < _parent.v.lifeChange)
   {
      if(_parent.v.nbrLife < _parent.v.lifeChange)
      {
         play();
      }
      var inverseScale = _parent.v.lifeScale - _parent.v.nbrLife;
      bar._xscale = Math.floor(inverseScale / _parent.v.lifeScale * 100);
      bar.gotoAndPlay(1);
      _parent.v.lifeChange = _parent.v.nbrLife;
   }
}
