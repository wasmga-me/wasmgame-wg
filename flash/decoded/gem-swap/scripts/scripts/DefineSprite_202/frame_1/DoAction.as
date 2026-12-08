function go()
{
   able = true;
   mark = getTimer();
   gotoAndStop("run");
   play();
}
function no(pause)
{
   if(pause)
   {
      save = time;
   }
   else
   {
      save = 0;
      mean = 0;
   }
   mark = 0;
   gotoAndStop("off");
}
function doView()
{
   var _loc1_;
   var _loc2_;
   _loc2_ = Math.floor(time / 60000);
   _loc1_ = Math.floor((time - _loc2_ * 60000) / 1000);
   view = _loc2_ + (_loc1_ >= 10 ? ":" : ":0") + _loc1_;
   var _loc3_;
   if(fine)
   {
      _loc3_ = Math.floor((time - _loc2_ * 60000 - _loc1_ * 1000) / 10);
      view += "." + (_loc3_ >= 10 ? _loc3_ : _loc3_ + "0");
   }
   return view;
}
function doRun()
{
   var _loc1_ = _parent;
   _loc1_.UpdateBar();
   if(time - _loc1_.mark > _loc1_.auto * 1000 && _loc1_.hints.length)
   {
      if(_loc1_.ready)
      {
         _loc1_.prompt.say("PromptTakeAHint");
         _loc1_.ShowHint();
      }
      _loc1_.mark = time;
   }
   if(_visible)
   {
      doView();
   }
}
gotoAndStop("off");
var mark = 0;
var time = 0;
var view = "";
var down = 0;
var mean = 0;
var able = false;
var fine = false;
var tell = false;
var user = "";
var term = 0;
