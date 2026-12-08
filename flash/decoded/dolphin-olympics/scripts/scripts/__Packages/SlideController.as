class SlideController extends Controller
{
   var accelID;
   var controlled;
   var slowID;
   var turnLeftID;
   var turnRightID;
   function SlideController(obj)
   {
      super(obj);
   }
   function stopAll()
   {
      clearInterval(this.accelID);
      this.accelID = null;
      clearInterval(this.turnRightID);
      this.turnRightID = null;
      clearInterval(this.turnLeftID);
      this.turnLeftID = null;
      clearInterval(this.slowID);
      this.slowID = null;
   }
   function enable(obj)
   {
      super(obj);
      trace("slide controller enabled");
   }
   function onKeyDown()
   {
      var _loc2_ = this.controlled.get_clip();
      if(this.controlled != null)
      {
         if(Key.isDown(38))
         {
            this.controlled.popSlide();
         }
      }
      else
      {
         trace("invalid controllable object found");
      }
   }
   function onKeyUp()
   {
      var _loc2_ = this.controlled.get_clip();
      if(this.controlled != null)
      {
         if(Key.isDown(38))
         {
         }
      }
   }
}
