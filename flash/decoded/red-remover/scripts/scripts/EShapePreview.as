package
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.utils.getDefinitionByName;
   
   public class EShapePreview extends MovieClip
   {
      
      internal var h:MovieClip;
      
      internal var step:Number;
      
      public function EShapePreview(param1:XML, param2:Number)
      {
         super();
         step = param2;
         init(param1);
      }
      
      public function init(param1:XML) : *
      {
         addShape(param1);
      }
      
      public function updateShape(param1:XML) : *
      {
         removeChild(h);
         addShape(param1);
      }
      
      public function MoveShapePreview(param1:*) : *
      {
         h.x = Math.round(mouseX / step) * step;
         h.y = Math.round(mouseY / step) * step;
      }
      
      public function addShape(param1:XML) : *
      {
         if(param1.s == "del" || param1.s == "copy" || param1.s == "cut")
         {
            h = new tool_holder();
            h.gotoAndStop(param1.s);
         }
         else
         {
            alpha = 0.5;
            h = new MovieClip();
            h.shape = new (getDefinitionByName(param1.s) as Class)();
            if(param1.d == 0)
            {
               h.shape.gotoAndStop("f" + param1.t);
            }
            else
            {
               h.shape.gotoAndStop(param1.t);
            }
            h.shape.width = param1.w;
            if(param1.s == "c")
            {
               h.shape.height = h.shape.width;
            }
            else
            {
               h.shape.height = param1.h;
            }
            h.shape.rotation = param1.a;
            h.addChild(h.shape);
            h.icon = new shape_icons();
            h.icon.gotoAndStop(param1.i);
            if(param1.d != 0)
            {
               h.icon.rotation = param1.d * 90 - 90;
               h.addChild(h.icon);
            }
            h.mouseEnabled = false;
            h.mouseChildren = false;
         }
         h.x = Math.round(mouseX / step) * step;
         h.y = Math.round(mouseY / step) * step;
         addChild(h);
         h.s = param1.s;
         addEventListener(Event.ENTER_FRAME,MoveShapePreview,false,0,true);
      }
   }
}

