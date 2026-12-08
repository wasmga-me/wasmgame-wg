function easeOutQuad(t, b, c, d)
{
   return (- c) * (t /= d) * (t - 2) + b;
}
function roPoint(mc_mc)
{
   _root.ballPointer_mc._y = mc_mc._y + 1;
   _root.ballPointer_mc._x = mc_mc._x - 38;
   mc_mc.gotoAndStop(2);
}
function pressPoint(id)
{
   _root.gotoAndStop(id);
   _root.attachMovie("change","change_mc",_root.getNextHighestDepth());
   _root.change_mc.timeCounter = 0;
   _root.change_mc.onRollOver = function()
   {
      this.useHandCursor = false;
   };
   _root.change_mc.onEnterFrame = function()
   {
      var _loc6_ = this.timeCounter;
      var _loc4_ = 100;
      var _loc3_ = -100;
      var _loc5_ = 25;
      var _loc7_ = _root.easeOutQuad(_loc6_,_loc4_,_loc3_,_loc5_);
      this._alpha = _loc7_;
      if(this._alpha == _loc4_ + _loc3_)
      {
         this.removeMovieClip();
      }
      this.timeCounter++;
   };
}
stop();
var menuEnter_snd = new Sound(_root);
var menuMove_snd = new Sound(_root);
var destroy_snd = new Sound(_root);
menuEnter_snd.attachSound("menuEnter");
menuMove_snd.attachSound("menuMove");
destroy_snd.attachSound("destroy");
