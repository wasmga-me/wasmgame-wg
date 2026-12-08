package rr_fla
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol188")]
   public dynamic class title_37 extends MovieClip
   {
      
      public var bygazbtn:SimpleButton;
      
      public function title_37()
      {
         super();
         addFrameScript(0,frame1);
      }
      
      internal function frame1() : *
      {
         bygazbtn.addEventListener(MouseEvent.CLICK,mgPressed,false,0,true);
      }
      
      public function mgPressed(param1:MouseEvent) : *
      {
         var _loc2_:String = null;
         var _loc3_:URLRequest = null;
         _loc2_ = "http://www.thegamehomepage.com/";
         _loc3_ = new URLRequest(_loc2_);
         navigateToURL(_loc3_,"_blank");
      }
   }
}

