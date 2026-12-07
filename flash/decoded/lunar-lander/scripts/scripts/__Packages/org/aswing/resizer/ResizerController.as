class org.aswing.resizer.ResizerController
{
   var _component;
   var _resizable;
   var _resizableDirectly;
   var _resizer;
   static var _map = new org.aswing.util.HashMap();
   function ResizerController(comp, resizer)
   {
      if(!comp)
      {
         throw new Error("illegal component when insert to ResizerContainer");
      }
      if(!_map.containsKey(comp.getID()))
      {
         this._registerComponent(comp,resizer);
      }
   }
   static function getController(comp)
   {
      if(_map.containsKey(comp.getID()))
      {
         return _map["get"](comp.getID());
      }
      return null;
   }
   static function isUnderResizerControl(comp)
   {
      return _map.containsKey(comp.getID());
   }
   static function init(comp, resizer)
   {
      var _loc1_;
      if(_map.containsKey(comp.getID()))
      {
         _loc1_ = _map["get"](comp.getID());
         if(resizer != undefined)
         {
            _loc1_.setResizer(resizer);
         }
         return _loc1_;
      }
      return new org.aswing.resizer.ResizerController(comp,resizer);
   }
   static function remove(comp)
   {
      var _loc1_;
      if(_map.containsKey(comp.getID()))
      {
         _loc1_ = _map.remove(comp.getID());
         _loc1_._destroy();
      }
   }
   function getComponent()
   {
      return this._component;
   }
   function isResizable()
   {
      return this._resizable;
   }
   function setResizable(b)
   {
      if(this._resizable != b)
      {
         this._resizable = b;
         this._resizer.setEnabled(this.isResizable());
      }
   }
   function getResizer()
   {
      return this._resizer;
   }
   function setResizer(r)
   {
      if(r != this._resizer && r != null)
      {
         this._destroyResizer();
         this._resizer = r;
         this._initResizer();
      }
   }
   function isResizeDirectly()
   {
      return this._resizableDirectly;
   }
   function setResizeDirectly(b)
   {
      this._resizableDirectly = b;
      this._resizer.setResizeDirectly(b);
   }
   function _registerComponent(comp, resizer)
   {
      this._component = comp;
      _map.put(comp.getID(),this);
      this._resizable = true;
      this._resizableDirectly = false;
      if(resizer == undefined)
      {
         resizer = new org.aswing.resizer.DefaultResizer();
      }
      this.setResizer(resizer);
   }
   function _initResizer()
   {
      this._resizer.setOwner(this.getComponent());
      this._resizer.setEnabled(this.isResizable());
      this._resizer.setResizeDirectly(this.isResizeDirectly());
   }
   function _destroyResizer()
   {
      this._resizer.destroy();
      this._resizer = null;
   }
   function _destroy()
   {
      this._destroyResizer();
      this._component = null;
   }
}
