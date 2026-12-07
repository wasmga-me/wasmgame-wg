trace("end ding");
bar._xscale = 0;
if(_parent.v.lifeScale == undefined)
{
   _parent.v.lifeScale = _parent.v.nbrLife;
}
var inverseScale = _parent.v.lifeScale - _parent.v.nbrLife;
bar._xscale = Math.floor(inverseScale / _parent.v.lifeScale * 100);
gotoAndStop(1);
