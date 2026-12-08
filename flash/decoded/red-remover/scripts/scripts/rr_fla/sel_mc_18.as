package rr_fla
{
   import flash.display.MovieClip;
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol127")]
   public dynamic class sel_mc_18 extends MovieClip
   {
      
      public var b:MovieClip;
      
      public var g:MovieClip;
      
      public var isSelected:Boolean;
      
      public function sel_mc_18()
      {
         super();
         addFrameScript(0,frame1);
      }
      
      public function select() : *
      {
         isSelected = true;
         b.gotoAndStop(2);
      }
      
      internal function frame1() : *
      {
         isSelected = false;
         mouseChildren = false;
         g.gotoAndStop(name);
         g.mouseEnabled = false;
         addEventListener(MouseEvent.MOUSE_OVER,mover);
         addEventListener(MouseEvent.MOUSE_OUT,mout);
         stop();
      }
      
      public function deselect() : *
      {
         isSelected = false;
         b.gotoAndStop(1);
      }
      
      public function mover(param1:MouseEvent) : *
      {
         b.gotoAndStop(2);
      }
      
      public function mout(param1:MouseEvent) : *
      {
         if(!isSelected)
         {
            b.gotoAndStop(1);
         }
      }
   }
}

