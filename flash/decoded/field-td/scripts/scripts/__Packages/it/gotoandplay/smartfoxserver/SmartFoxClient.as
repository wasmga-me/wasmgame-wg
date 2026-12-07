class it.gotoandplay.smartfoxserver.SmartFoxClient extends XMLSocket
{
   var activeRoomId;
   var arrayTags;
   var changingRoom;
   var debug;
   var isConnected;
   var messageHandlers;
   var myUserId;
   var myUserName;
   var objRef;
   var onClose;
   var onConnect;
   var onConnectionLost;
   var onData;
   var onXML;
   var os;
   var playerId;
   var roomList;
   var t1;
   var majVersion = 0;
   var minVersion = 8;
   var subVersion = 0;
   function SmartFoxClient(objRef)
   {
      super();
      this.objRef = objRef;
      this.os = it.gotoandplay.smartfoxserver.ObjectSerializer.getInstance();
      this.roomList = new Object();
      this.activeRoomId = null;
      this.myUserId = null;
      this.myUserName = "";
      this.playerId = null;
      this.debug = false;
      this.isConnected = false;
      this.changingRoom = false;
      this.arrayTags = {userList:true,rmList:true,vars:true};
      this.messageHandlers = new Object();
      this.onConnect = this.connectionEstablished;
      this.onData = this.gotData;
      this.onXML = this.xmlReceived;
      this.onClose = this.connectionClosed;
      this.setupMessageHandlers();
   }
   function setupMessageHandlers()
   {
      this.addMessageHandler("sys",this.handleSysMessages);
   }
   function addMessageHandler(handlerId, handlerMethod)
   {
      if(this.messageHandlers[handlerId] == undefined)
      {
         this.messageHandlers[handlerId] = new Object();
         this.messageHandlers[handlerId].handleMessage = handlerMethod;
      }
      else
      {
         trace("Warning: [" + handlerId + "] handler could not be created. A handler with this name already exist!");
      }
   }
   function handleSysMessages(xmlObj, scope)
   {
      var _loc14_ = xmlObj.attributes.action;
      var _loc22_ = xmlObj.attributes.r;
      var _loc37_;
      var _loc9_;
      var _loc7_;
      var _loc3_;
      var _loc6_;
      var _loc15_;
      var _loc16_;
      var _loc40_;
      var _loc35_;
      var _loc20_;
      var _loc21_;
      var _loc2_;
      var _loc4_;
      var _loc18_;
      var _loc8_;
      var _loc17_;
      var _loc19_;
      var _loc29_;
      var _loc13_;
      var _loc24_;
      var _loc11_;
      var _loc25_;
      var _loc39_;
      var _loc44_;
      var _loc38_;
      var _loc28_;
      var _loc45_;
      var _loc32_;
      var _loc27_;
      var _loc12_;
      var _loc23_;
      var _loc41_;
      var _loc30_;
      var _loc26_;
      var _loc33_;
      var _loc42_;
      var _loc46_;
      var _loc43_;
      var _loc31_;
      var _loc34_;
      var _loc36_;
      if(_loc14_ == "apiOK")
      {
         scope.onConnection(true);
      }
      else if(_loc14_ == "apiKO")
      {
         scope.onConnection(false);
         trace("--------------------------------------------------------");
         trace(" WARNING! The API you are using are not compatible with ");
         trace(" the SmartFoxServer you\'re trying to connect to");
         trace("--------------------------------------------------------");
      }
      else if(_loc14_ == "logOK")
      {
         scope.myUserId = xmlObj.login.attributes.id;
         scope.myUserName = xmlObj.login.attributes.n;
         scope.onLogin({success:true,name:scope.myUserName,error:""});
         scope.getRoomList();
      }
      else if(_loc14_ == "logKO")
      {
         _loc37_ = xmlObj.login.attributes.e;
         scope.onLogin({success:false,name:"",error:_loc37_});
      }
      else if(_loc14_ == "rmList")
      {
         _loc9_ = xmlObj.rmList.rmList;
         scope.roomList = new Array();
         for(var _loc5_ in _loc9_)
         {
            _loc7_ = _loc9_[_loc5_].attributes.id;
            _loc3_ = _loc9_[_loc5_].attributes;
            _loc6_ = _loc3_.id;
            _loc15_ = _loc9_[_loc5_].n.value;
            _loc16_ = Number(_loc3_.max);
            _loc40_ = !_loc3_.temp ? false : true;
            _loc35_ = !_loc3_.game ? false : true;
            _loc20_ = !_loc3_.priv ? false : true;
            _loc21_ = Number(_loc3_.ucnt);
            scope.roomList[_loc7_] = new it.gotoandplay.smartfoxserver.Room(_loc6_,_loc15_,_loc16_,_loc40_,_loc35_,_loc20_);
            scope.roomList[_loc7_].userCount = _loc21_;
            _loc2_ = _loc9_[_loc5_].vars.vars;
            _loc4_ = 0;
            while(_loc4_ < _loc2_.length)
            {
               _loc18_ = _loc2_[_loc4_].attributes.n;
               _loc8_ = _loc2_[_loc4_].attributes.t;
               _loc17_ = _loc2_[_loc4_].value;
               if(_loc8_ == "b")
               {
                  _loc19_ = Boolean;
               }
               else if(_loc8_ == "n")
               {
                  _loc19_ = Number;
               }
               else if(_loc8_ == "s")
               {
                  _loc19_ = String;
               }
               else if(_loc8_ == "x")
               {
                  _loc19_ = function(n)
                  {
                     return null;
                  };
               }
               scope.roomList[_loc7_].variables[_loc18_] = _loc19_(_loc17_);
               _loc4_ = _loc4_ + 1;
            }
         }
         scope.onRoomListUpdate(scope.roomList);
      }
      else if(_loc14_ == "joinOK")
      {
         _loc29_ = xmlObj.userList.attributes.r;
         _loc13_ = xmlObj.userList.userList;
         scope.activeRoomId = Number(_loc29_);
         _loc24_ = scope.roomList[_loc29_];
         _loc24_.userList = new Object();
         scope.playerId = xmlObj.pid.attributes.id;
         _loc5_ = 0;
         while(_loc5_ < _loc13_.length)
         {
            _loc15_ = _loc13_[_loc5_].attributes.name;
            _loc6_ = _loc13_[_loc5_].attributes.id;
            _loc24_.userList[_loc6_] = new it.gotoandplay.smartfoxserver.User(_loc6_,_loc15_);
            _loc11_ = _loc13_[_loc5_].vars.vars;
            _loc24_.userList[_loc6_].variables = {};
            _loc25_ = _loc24_.userList[_loc6_].variables;
            _loc4_ = 0;
            while(_loc4_ < _loc11_.length)
            {
               _loc18_ = _loc11_[_loc4_].attributes.n;
               _loc8_ = _loc11_[_loc4_].attributes.t;
               _loc17_ = _loc11_[_loc4_].value;
               if(_loc8_ == "b")
               {
                  _loc19_ = Boolean;
               }
               else if(_loc8_ == "n")
               {
                  _loc19_ = Number;
               }
               else if(_loc8_ == "s")
               {
                  _loc19_ = String;
               }
               else if(_loc8_ == "x")
               {
                  _loc19_ = function(n)
                  {
                     return null;
                  };
               }
               _loc25_[_loc18_] = _loc19_(_loc17_);
               _loc4_ = _loc4_ + 1;
            }
            _loc5_ = _loc5_ + 1;
         }
         scope.changingRoom = false;
         scope.onJoinRoom(scope.roomList[_loc29_]);
      }
      else if(_loc14_ == "joinKO")
      {
         scope.changingRoom = false;
         _loc39_ = xmlObj.error.attributes.msg;
         scope.onJoinRoomError(_loc39_);
      }
      else if(_loc14_ == "userEnterRoom")
      {
         _loc44_ = xmlObj.user.attributes.id;
         _loc38_ = xmlObj.user.attributes.name;
         _loc24_ = scope.roomList[_loc22_];
         _loc24_.userList[_loc44_] = new it.gotoandplay.smartfoxserver.User(_loc44_,_loc38_);
         _loc11_ = xmlObj.user.vars.vars;
         _loc24_.userList[_loc44_].variables = {};
         _loc25_ = _loc24_.userList[_loc44_].variables;
         _loc4_ = 0;
         while(_loc4_ < _loc11_.length)
         {
            _loc18_ = _loc11_[_loc4_].attributes.n;
            _loc8_ = _loc11_[_loc4_].attributes.t;
            _loc17_ = _loc11_[_loc4_].value;
            if(_loc8_ == "b")
            {
               _loc19_ = Boolean;
            }
            else if(_loc8_ == "n")
            {
               _loc19_ = Number;
            }
            else if(_loc8_ == "s")
            {
               _loc19_ = String;
            }
            else if(_loc8_ == "x")
            {
               _loc19_ = function(n)
               {
                  return null;
               };
            }
            _loc25_[_loc18_] = _loc19_(_loc17_);
            _loc4_ = _loc4_ + 1;
         }
         scope.onUserEnterRoom(_loc22_,_loc24_.userList[_loc44_]);
      }
      else if(_loc14_ == "userGone")
      {
         _loc44_ = xmlObj.user.attributes.id;
         _loc24_ = scope.roomList[_loc22_];
         _loc38_ = _loc24_.userList[_loc44_].name;
         delete _loc24_.userList[_loc44_];
         scope.onUserLeaveRoom(_loc22_,_loc44_,_loc38_);
      }
      else if(_loc14_ == "pubMsg")
      {
         _loc44_ = xmlObj.user.attributes.id;
         _loc28_ = xmlObj.txt.value;
         _loc28_ = scope.os.decodeEntities(_loc28_.toString());
         scope.onPublicMessage(_loc28_.toString(),scope.roomList[_loc22_].userList[_loc44_]);
      }
      else if(_loc14_ == "prvMsg")
      {
         _loc44_ = xmlObj.user.attributes.id;
         _loc28_ = xmlObj.txt.value;
         _loc28_ = scope.os.decodeEntities(_loc28_);
         scope.onPrivateMessage(_loc28_.toString(),scope.roomList[_loc22_].userList[_loc44_]);
      }
      else if(_loc14_ == "dataObj")
      {
         _loc45_ = xmlObj.user.attributes.id;
         _loc32_ = xmlObj.dataObj.value;
         trace("XML: " + _loc32_);
         _loc27_ = scope.os.deserialize(_loc32_);
         trace("GOT OBJECT : " + _loc27_);
         scope.dumpObj(_loc27_);
         scope.onObjectReceived(_loc27_,scope.roomList[_loc22_].userList[_loc45_]);
      }
      else if(_loc14_ == "uVarsUpdate")
      {
         _loc44_ = xmlObj.user.attributes.id;
         _loc12_ = xmlObj.vars.vars;
         _loc23_ = scope.roomList[_loc22_].userList[_loc44_];
         if(_loc23_.variables == undefined)
         {
            _loc23_.variables = {};
         }
         _loc4_ = 0;
         while(_loc4_ < _loc12_.length)
         {
            _loc18_ = _loc12_[_loc4_].attributes.n;
            _loc8_ = _loc12_[_loc4_].attributes.t;
            _loc17_ = _loc12_[_loc4_].value;
            if(_loc8_ == "b")
            {
               _loc19_ = Boolean;
            }
            else if(_loc8_ == "n")
            {
               _loc19_ = Number;
            }
            else if(_loc8_ == "s")
            {
               _loc19_ = String;
            }
            else if(_loc8_ == "x")
            {
               _loc19_ = function(n)
               {
                  return null;
               };
            }
            _loc23_.variables[_loc18_] = _loc19_(_loc17_);
            _loc4_ = _loc4_ + 1;
         }
         scope.onUserVariablesUpdate(_loc23_);
      }
      else if(_loc14_ == "rVarsUpdate")
      {
         _loc12_ = xmlObj.vars.vars;
         _loc24_ = scope.roomList[_loc22_];
         _loc24_.variables = new Object();
         _loc4_ = 0;
         while(_loc4_ < _loc12_.length)
         {
            _loc18_ = _loc12_[_loc4_].attributes.n;
            _loc8_ = _loc12_[_loc4_].attributes.t;
            _loc17_ = _loc12_[_loc4_].value;
            if(_loc8_ == "b")
            {
               _loc19_ = Boolean;
            }
            else if(_loc8_ == "n")
            {
               _loc19_ = Number;
            }
            else if(_loc8_ == "s")
            {
               _loc19_ = String;
            }
            else if(_loc8_ == "x")
            {
               _loc19_ = function(n)
               {
                  return null;
               };
            }
            _loc24_.variables[_loc18_] = _loc19_(_loc17_);
            _loc4_ = _loc4_ + 1;
         }
         scope.onRoomVariablesUpdate(_loc24_);
      }
      else if(_loc14_ == "createRmKO")
      {
         _loc37_ = xmlObj.room.attributes.e;
         scope.onCreateRoomError(_loc37_);
      }
      else if(_loc14_ == "uCount")
      {
         _loc41_ = xmlObj.attributes.c;
         _loc30_ = scope.roomList[_loc22_];
         _loc30_.userCount = Number(_loc41_);
         scope.onUserCountChange(_loc30_);
      }
      else if(_loc14_ == "roomAdd")
      {
         _loc26_ = xmlObj.rm.attributes;
         _loc33_ = _loc26_.id;
         _loc42_ = xmlObj.rm.name.value;
         _loc46_ = Number(_loc26_.max);
         _loc40_ = !_loc26_.temp ? false : true;
         _loc35_ = !_loc26_.game ? false : true;
         _loc43_ = !_loc26_.priv ? false : true;
         _loc31_ = new it.gotoandplay.smartfoxserver.Room(_loc33_,_loc42_,_loc46_,_loc40_,_loc35_,_loc43_);
         scope.roomList[_loc33_] = _loc31_;
         scope.onRoomAdded(_loc31_);
      }
      else if(_loc14_ == "roomDel")
      {
         _loc34_ = xmlObj.rm.attributes.id;
         _loc36_ = scope.roomList[_loc34_];
         delete scope.roomList[_loc34_];
         scope.onRoomDeleted(_loc36_);
      }
      else if(_loc14_ == "roundTripRes")
      {
         scope.t2 = getTimer();
         scope.onRoundTripResponse(scope.t2 - scope.t1);
      }
   }
   function dumpObj(obj)
   {
      if(this.debug)
      {
         trace("------------------------------------------------");
         trace("+ Object Dump                                  +");
         trace("------------------------------------------------");
         trace("Obj TYPE:" + typeof obj);
         for(var _loc3_ in obj)
         {
            trace(_loc3_ + " > " + obj[_loc3_]);
         }
      }
      else
      {
         trace("nodebug");
      }
   }
   function login(zone, nick, pass)
   {
      var _loc3_ = {t:"sys"};
      var _loc2_ = "<login z=\'" + zone + "\'><nick><![CDATA[" + nick + "]]></nick><pword><![CDATA[" + pass + "]]></pword></login>";
      this.send(_loc3_,"login",0,_loc2_);
   }
   function getRoomList()
   {
      var _loc2_ = {t:"sys"};
      this.send(_loc2_,"getRmList",!this.activeRoomId ? "-1" : this.activeRoomId,"");
   }
   function autoJoin()
   {
      var _loc2_ = {t:"sys"};
      this.send(_loc2_,"autoJoin",!this.activeRoomId ? "-1" : this.activeRoomId,"");
   }
   function joinRoom(newRoom, pword, dontLeave, oldRoom)
   {
      var _loc2_ = null;
      var _loc8_;
      var _loc6_;
      var _loc5_;
      var _loc7_;
      if(!this.changingRoom)
      {
         if(typeof newRoom == "number")
         {
            _loc2_ = newRoom;
         }
         else
         {
            for(var _loc4_ in this.roomList)
            {
               if(this.roomList[_loc4_].name == newRoom)
               {
                  _loc2_ = this.roomList[_loc4_].id;
                  break;
               }
            }
         }
         if(_loc2_ != null)
         {
            _loc8_ = {t:"sys"};
            _loc6_ = !dontLeave ? "1" : "0";
            if(oldRoom)
            {
               _loc5_ = oldRoom;
            }
            else
            {
               _loc5_ = this.activeRoomId;
            }
            if(this.activeRoomId == null)
            {
               _loc6_ = "0";
               _loc5_ = -1;
            }
            _loc7_ = "<room id=\'" + _loc2_ + "\' pwd=\'" + pword + "\' leave=\'" + _loc6_ + "\' old=\'" + _loc5_ + "\' />";
            this.send(_loc8_,"joinRoom",!this.activeRoomId ? -1 : this.activeRoomId,_loc7_);
            this.changingRoom = true;
         }
         else
         {
            trace("SmartFoxError: requested room to join does not exist!");
         }
      }
   }
   function sendPublicMessage(msg, roomId)
   {
      if(roomId == undefined)
      {
         roomId = this.activeRoomId;
      }
      var _loc2_ = {t:"sys"};
      var _loc3_ = "<txt><![CDATA[" + this.os.encodeEntities(msg) + "]]></txt>";
      this.send(_loc2_,"pubMsg",roomId,_loc3_);
   }
   function sendPrivateMessage(msg, userId, roomId)
   {
      if(roomId == undefined)
      {
         roomId = this.activeRoomId;
      }
      var _loc2_ = {t:"sys"};
      var _loc3_ = "<txt rcp=\'" + userId + "\'><![CDATA[" + this.os.encodeEntities(msg) + "]]></txt>";
      this.send(_loc2_,"prvMsg",roomId,_loc3_);
   }
   function sendObject(obj, roomId)
   {
      if(roomId == undefined)
      {
         roomId = this.activeRoomId;
      }
      var _loc2_ = "<![CDATA[" + this.os.serialize(obj) + "]]>";
      var _loc3_ = {t:"sys"};
      this.send(_loc3_,"asObj",roomId,_loc2_);
   }
   function setUserVariables(varObj, roomId)
   {
      if(roomId == undefined)
      {
         roomId = this.activeRoomId;
      }
      var _loc7_ = {t:"sys"};
      var _loc5_ = "<vars>";
      var _loc2_;
      var _loc3_;
      for(var _loc6_ in varObj)
      {
         _loc2_ = varObj[_loc6_];
         _loc3_ = null;
         if(typeof _loc2_ == "boolean")
         {
            _loc3_ = "b";
            _loc2_ = !_loc2_ ? 0 : 1;
         }
         else if(typeof _loc2_ == "number")
         {
            _loc3_ = "n";
         }
         else if(typeof _loc2_ == "string")
         {
            _loc3_ = "s";
         }
         else if(typeof _loc2_ == "null")
         {
            _loc3_ = "x";
         }
         if(_loc3_ != null)
         {
            _loc5_ += "<var n=\'" + _loc6_ + "\' t=\'" + _loc3_ + "\'><![CDATA[" + _loc2_ + "]]></var>";
         }
      }
      _loc5_ += "</vars>";
      this.send(_loc7_,"setUvars",roomId,_loc5_);
   }
   function createRoom(roomObj)
   {
      var _loc7_ = this.activeRoomId;
      var _loc6_ = {t:"sys"};
      var _loc8_ = !roomObj.updatable ? 0 : 1;
      var _loc4_ = !roomObj.isGame ? 0 : 1;
      var _loc5_ = 1;
      if(_loc4_ && roomObj.exitCurrentRoom != undefined)
      {
         _loc5_ = !roomObj.exitCurrentRoom ? 0 : 1;
      }
      var _loc2_ = "<room upd=\'" + _loc8_ + "\' tmp=\'1\' gam=\'" + _loc4_ + "\' exit=\'" + _loc5_ + "\'>";
      _loc2_ += "<name><![CDATA[" + roomObj.name + "]]></name>";
      _loc2_ += "<pwd><![CDATA[" + roomObj.password + "]]></pwd>";
      _loc2_ += "<max>" + roomObj.maxUsers + "</max>";
      _loc2_ += "<vars></vars>";
      _loc2_ += "</room>";
      this.send(_loc6_,"createRoom",_loc7_,_loc2_);
   }
   function getRoom(roomId)
   {
      if(typeof roomId == "number")
      {
         return this.roomList[roomId];
      }
      var _loc2_;
      if(typeof roomId == "string")
      {
         for(var _loc4_ in this.roomList)
         {
            _loc2_ = this.roomList[_loc4_];
            if(_loc2_.getName() == roomId)
            {
               return _loc2_;
            }
         }
      }
   }
   function getActiveRoom()
   {
      return this.roomList[this.activeRoomId];
   }
   function setRoomVariables(varObj, roomId)
   {
      if(roomId == undefined)
      {
         roomId = this.activeRoomId;
      }
      var _loc11_ = {t:"sys"};
      var _loc9_ = "<vars>";
      var _loc4_;
      var _loc6_;
      var _loc2_;
      var _loc7_;
      var _loc5_;
      var _loc3_;
      for(var _loc10_ in varObj)
      {
         _loc4_ = varObj[_loc10_];
         _loc6_ = _loc4_.name;
         _loc2_ = _loc4_.val;
         _loc7_ = !_loc4_.priv ? "0" : "1";
         _loc5_ = !_loc4_.persistent ? "0" : "1";
         _loc3_ = null;
         if(typeof _loc2_ == "boolean")
         {
            _loc3_ = "b";
            _loc2_ = !_loc2_ ? 0 : 1;
         }
         else if(typeof _loc2_ == "number")
         {
            _loc3_ = "n";
         }
         else if(typeof _loc2_ == "string")
         {
            _loc3_ = "s";
         }
         else if(typeof _loc2_ == "null")
         {
            _loc3_ = "x";
         }
         if(_loc3_ != null)
         {
            _loc9_ += "<var n=\'" + _loc6_ + "\' t=\'" + _loc3_ + "\' pr=\'" + _loc7_ + "\' pe=\'" + _loc5_ + "\'><![CDATA[" + _loc2_ + "]]></var>";
         }
      }
      _loc9_ += "</vars>";
      this.send(_loc11_,"setRvars",roomId,_loc9_);
   }
   function roundTripBench()
   {
      this.t1 = getTimer();
      var _loc2_ = {t:"sys"};
      this.send(_loc2_,"roundTrip",this.activeRoomId,"");
   }
   function send(header, action, fromRoom, message)
   {
      var _loc3_ = this.makeHeader(header);
      _loc3_ += "<body action=\'" + action + "\' r=\'" + fromRoom + "\'>" + message + "</body>" + this.closeHeader();
      if(this.debug)
      {
         trace("[Sending]: " + _loc3_ + "\n");
      }
      super.send(_loc3_);
   }
   function sendString(message)
   {
      super.send(message);
   }
   function gotData(message)
   {
      if(message.charAt(0) == "%")
      {
         this.strReceived(message);
      }
      else if(message.charAt(0) == "<")
      {
         this.onXML(new XML(message));
      }
   }
   function connectionEstablished()
   {
      var _loc3_ = {t:"sys"};
      var _loc2_ = "<ver v=\'" + this.majVersion.toString() + this.minVersion.toString() + this.subVersion.toString() + "\' />";
      this.send(_loc3_,"verChk",0,_loc2_);
   }
   function connectionClosed()
   {
      this.onConnectionLost();
   }
   function connect(serverIp, serverPort)
   {
      super.connect(serverIp,serverPort);
   }
   function disconnect()
   {
      this.close();
      this.onConnectionLost();
   }
   function xmlReceived(message)
   {
      var _loc2_ = new Object();
      this.message2Object(message.childNodes,_loc2_);
      if(this.debug)
      {
         trace("[Received]: " + message);
      }
      var _loc3_ = _loc2_.msg.attributes.t;
      this.messageHandlers[_loc3_].handleMessage(_loc2_.msg.body,this,"xml");
   }
   function strReceived(message)
   {
      var _loc2_ = message.substr(1,message.length - 2).split("%");
      if(this.debug)
      {
         trace("[Received - Str]: " + message + "\n");
      }
      var _loc4_ = _loc2_[0];
      this.messageHandlers[_loc4_].handleMessage(_loc2_.splice(1,_loc2_.length - 1),this,"str");
   }
   function message2Object(xmlNodes, parentObj)
   {
      var _loc8_ = 0;
      var _loc7_ = null;
      var _loc3_;
      var _loc4_;
      var _loc5_;
      var _loc2_;
      var _loc9_;
      while(_loc8_ < xmlNodes.length)
      {
         _loc3_ = xmlNodes[_loc8_];
         _loc4_ = _loc3_.nodeName;
         _loc5_ = _loc3_.nodeValue;
         if(parentObj instanceof Array)
         {
            _loc7_ = new Object();
            parentObj.push(_loc7_);
            _loc7_ = parentObj[parentObj.length - 1];
         }
         else
         {
            parentObj[_loc4_] = new Object();
            _loc7_ = parentObj[_loc4_];
         }
         for(var _loc11_ in _loc3_.attributes)
         {
            if(typeof _loc7_.attributes == "undefined")
            {
               _loc7_.attributes = new Object();
            }
            _loc2_ = _loc3_.attributes[_loc11_];
            if(!isNaN(_loc2_))
            {
               _loc2_ = Number(_loc2_);
            }
            if(_loc2_.toLowerCase() == "true")
            {
               _loc2_ = true;
            }
            else if(_loc2_.toLowerCase() == "false")
            {
               _loc2_ = false;
            }
            _loc7_.attributes[_loc11_] = _loc2_;
         }
         if(this.arrayTags[_loc4_])
         {
            _loc7_[_loc4_] = new Array();
            _loc7_ = _loc7_[_loc4_];
         }
         if(_loc3_.hasChildNodes() && _loc3_.firstChild.nodeValue == undefined)
         {
            _loc9_ = _loc3_.childNodes;
            this.message2Object(_loc9_,_loc7_);
         }
         else
         {
            _loc5_ = _loc3_.firstChild.nodeValue;
            if(!isNaN(_loc5_))
            {
               _loc5_ = Number(_loc5_);
            }
            _loc7_.value = _loc5_;
         }
         _loc8_ = _loc8_ + 1;
      }
   }
   function makeHeader(headerObj)
   {
      var _loc2_ = "<msg";
      for(var _loc3_ in headerObj)
      {
         _loc2_ += " " + _loc3_ + "=\'" + headerObj[_loc3_] + "\'";
      }
      _loc2_ += ">";
      return _loc2_;
   }
   function closeHeader()
   {
      return "</msg>";
   }
}
