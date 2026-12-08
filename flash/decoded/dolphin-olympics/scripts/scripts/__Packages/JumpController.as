class JumpController extends Controller
{
   var controlled;
   var ids;
   var rollID;
   var turnLeftID;
   var turnRightID;
   var upID;
   function JumpController(obj)
   {
      super(obj);
      this.ids = [this.upID,this.turnRightID,this.turnLeftID];
   }
   function stopAll()
   {
      clearInterval(this.turnRightID);
      this.turnRightID = null;
      clearInterval(this.turnLeftID);
      this.turnLeftID = null;
      clearInterval(this.rollID);
      this.rollID = null;
      this.controlled.stopRoll();
   }
   function onKeyDown()
   {
      super.onKeyDown();
      if(this.controlled != null)
      {
         if(Key.isDown(37))
         {
            if(this.turnLeftID == null)
            {
               clearInterval(this.turnRightID);
               this.turnLeftID = setInterval(this.controlled,"turn_left",this.controlled.get_turnSpeed());
            }
         }
         if(Key.isDown(39))
         {
            if(this.turnRightID == null)
            {
               clearInterval(this.turnLeftID);
               this.turnRightID = setInterval(this.controlled,"turn_right",this.controlled.get_turnSpeed());
            }
         }
         if(Key.isDown(40))
         {
            if(this.rollID == null)
            {
               this.rollID = setInterval(this.controlled,"roll",100);
            }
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
         if(!Key.isDown(40))
         {
            clearInterval(this.rollID);
            this.controlled.stopRoll();
            this.rollID = null;
         }
         if(!Key.isDown(37))
         {
            clearInterval(this.turnLeftID);
            this.turnLeftID = null;
         }
         if(!Key.isDown(39))
         {
            clearInterval(this.turnRightID);
            this.turnRightID = null;
         }
         if(!Key.isDown(37) && !Key.isDown(39))
         {
            this.controlled.glide();
         }
         if(!Key.isDown(37) && !Key.isDown(39) && !Key.isDown(40))
         {
            this.controlled.glide();
         }
      }
   }
}
