var §\x01§ = 216;
var §\x0f§ = 1;
class mochi.MochiServices
{
   var _callbacks;
   var isLoading;
   var startTime;
   var waitInterval;
   static var _clip;
   static var _container;
   static var _id;
   static var _listenChannel;
   static var _loader;
   static var _loaderListener;
   static var _rcvChannel;
   static var _rcvChannelName;
   static var _sendChannel;
   static var _sendChannelName;
   static var onError;
   static var _gatewayURL = "http://www.mochiads.com/static/lib/services/services.swf";
   static var _listenChannelName = "__mochiservices";
   static var _connecting = false;
   static var _connected = false;
   function MochiServices()
   {
   }
   static function get id()
   {
      return _id;
   }
   static function get clip()
   {
      return _container;
   }
   static function get childClip()
   {
      return _clip;
   }
   static function getVersion()
   {
      return "1.31";
   }
   static function allowDomains(server)
   {
      var _loc1_ = server.split("/")[2].split(":")[0];
      if(System.security)
      {
         if(System.security.allowDomain)
         {
            System.security.allowDomain("*");
            System.security.allowDomain(_loc1_);
         }
         if(System.security.allowInsecureDomain)
         {
            System.security.allowInsecureDomain("*");
            System.security.allowInsecureDomain(_loc1_);
         }
      }
      return _loc1_;
   }
   static function get isNetworkAvailable()
   {
      var _loc1_;
      if(System.security)
      {
         _loc1_ = System.security;
         if(_loc1_.sandboxType == "localWithFile")
         {
            return false;
         }
      }
      return true;
   }
   static function set comChannelName(val)
   {
      if(val != undefined)
      {
         if(val.length > 3)
         {
            _sendChannelName = val + "_fromgame";
            _rcvChannelName = val;
            initComChannels();
         }
      }
   }
   static function get connected()
   {
      return _connected;
   }
   static function connect(id, clip, onError)
   {
      if(!_connected && _clip == undefined)
      {
         trace("MochiServices Connecting...");
         _connecting = true;
         init(id,clip);
      }
      if(onError != undefined)
      {
         mochi.MochiServices.onError = onError;
      }
      else if(mochi.MochiServices.onError == undefined)
      {
         mochi.MochiServices.onError = function(errorCode)
         {
            trace(errorCode);
         };
      }
   }
   static function disconnect()
   {
      if(_connected || _connecting)
      {
         _connecting = _connected = false;
         flush(true);
         if(_clip != undefined)
         {
            _clip.removeMovieClip();
            delete _clip;
         }
         _listenChannel.close();
         _rcvChannel.close();
      }
   }
   static function init(id, clip)
   {
      _id = id;
      if(clip != undefined)
      {
         _container = clip;
      }
      else
      {
         _container = _root;
      }
      loadCommunicator(id,_container);
   }
   static function loadCommunicator(id, clip)
   {
      var _loc2_ = "_mochiservices_com_" + id;
      if(_clip != null)
      {
         return _clip;
      }
      if(!isNetworkAvailable)
      {
         return null;
      }
      allowDomains(_gatewayURL);
      _clip = clip.createEmptyMovieClip(_loc2_,10336,false);
      _loader = new MovieClipLoader();
      if(_loaderListener.waitInterval != null)
      {
         clearInterval(_loaderListener.waitInterval);
      }
      _loaderListener = {};
      _loaderListener.onLoadError = function(target_mc, errorCode, httpStatus)
      {
         trace("MochiServices could not load.");
         disconnect();
         onError.apply(null,[errorCode]);
      };
      _loaderListener.onLoadStart = function(target_mc)
      {
         this.isLoading = true;
      };
      _loaderListener.startTime = getTimer();
      _loaderListener.wait = function()
      {
         if(getTimer() - this.startTime > 10000)
         {
            if(!this.isLoading)
            {
               disconnect();
               onError.apply(null,["IOError"]);
            }
            clearInterval(this.waitInterval);
         }
      };
      _loaderListener.waitInterval = setInterval(_loaderListener,"wait",1000);
      _loader.addListener(_loaderListener);
      _loader.loadClip(_gatewayURL,_clip);
      _sendChannel = new LocalConnection();
      _sendChannel._queue = [];
      _rcvChannel = new LocalConnection();
      _rcvChannel.allowDomain = function(d)
      {
         return true;
      };
      _rcvChannel.allowInsecureDomain = _rcvChannel.allowDomain;
      _rcvChannel._nextcallbackID = 0;
      _rcvChannel._callbacks = {};
      listen();
      return _clip;
   }
   static function onStatus(infoObject)
   {
      var _loc0_;
      if((_loc0_ = infoObject.level) === "error")
      {
         _connected = false;
         _listenChannel.connect(_listenChannelName);
      }
   }
   static function listen()
   {
      _listenChannel = new LocalConnection();
      _listenChannel.handshake = function(args)
      {
         comChannelName = args.newChannel;
      };
      _listenChannel.allowDomain = function(d)
      {
         return true;
      };
      _listenChannel.allowInsecureDomain = _listenChannel.allowDomain;
      _listenChannel.connect(_listenChannelName);
      trace("Waiting for MochiAds services to connect...");
   }
   static function initComChannels()
   {
      if(!_connected)
      {
         _sendChannel.onStatus = function(infoObject)
         {
            onStatus(infoObject);
         };
         _sendChannel.send(_sendChannelName,"onReceive",{methodName:"handshakeDone"});
         _sendChannel.send(_sendChannelName,"onReceive",{methodName:"registerGame",id:_id,clip:_clip,version:getVersion()});
         _rcvChannel.onStatus = function(infoObject)
         {
            onStatus(infoObject);
         };
         _rcvChannel.onReceive = function(pkg)
         {
            var _loc5_ = pkg.callbackID;
            var _loc4_ = this._callbacks[_loc5_];
            if(!_loc4_)
            {
               return undefined;
            }
            var _loc2_ = _loc4_.callbackMethod;
            var _loc3_ = _loc4_.callbackObject;
            if(_loc3_ && typeof _loc2_ == "string")
            {
               _loc2_ = _loc3_[_loc2_];
            }
            if(_loc2_ != undefined)
            {
               _loc2_.apply(_loc3_,pkg.args);
            }
            delete this._callbacks[_loc5_];
         };
         _rcvChannel.onError = function()
         {
            onError.apply(null,["IOError"]);
         };
         _rcvChannel.connect(_rcvChannelName);
         trace("connected!");
         _connecting = false;
         _connected = true;
         _listenChannel.close();
         while(_sendChannel._queue.length > 0)
         {
            _sendChannel.send(_sendChannelName,"onReceive",_sendChannel._queue.shift());
         }
      }
   }
   static function flush(error)
   {
      var _loc1_;
      var _loc2_;
      while(_sendChannel._queue.length > 0)
      {
         _loc1_ = _sendChannel._queue.shift();
         false;
         if(_loc1_.callbackID != null)
         {
            _loc2_ = _rcvChannel._callbacks[_loc1_.callbackID];
         }
         delete _rcvChannel._callbacks[_loc1_.callbackID];
         if(error)
         {
            handleError(_loc1_.args,_loc2_.callbackObject,_loc2_.callbackMethod);
         }
      }
   }
   static function handleError(args, callbackObject, callbackMethod)
   {
      if(args != null)
      {
         if(args.onError != null)
         {
            args.onError.apply(null,["NotConnected"]);
         }
      }
      if(callbackMethod != null)
      {
         args = {};
         args.error = true;
         args.errorCode = "NotConnected";
         if(callbackObject != null && typeof callbackMethod == "string")
         {
            callbackObject[callbackMethod](args);
         }
         else if(callbackMethod != null)
         {
            callbackMethod.apply(args);
         }
      }
   }
   static function send(methodName, args, callbackObject, callbackMethod)
   {
      if(_connected)
      {
         _sendChannel.send(_sendChannelName,"onReceive",{methodName:methodName,args:args,callbackID:_rcvChannel._nextcallbackID});
      }
      else
      {
         if(_clip == undefined || !_connecting)
         {
            onError.apply(null,["NotConnected"]);
            handleError(args,callbackObject,callbackMethod);
            flush(true);
            return undefined;
         }
         _sendChannel._queue.push({methodName:methodName,args:args,callbackID:_rcvChannel._nextcallbackID});
      }
      _rcvChannel._callbacks[_rcvChannel._nextcallbackID] = {callbackObject:callbackObject,callbackMethod:callbackMethod};
      _rcvChannel._nextcallbackID++;
   }
}
